use std::{
    collections::HashMap,
    io::Write,
    net::TcpListener,
    os::fd::{AsRawFd, RawFd},
};

use crate::{
    ae::EventLoop,
    client::Client,
    command::{CommandFlags, build_command_table},
    config::Config,
    db::DB,
    resp::RESPValue,
};
use crate::{ae::Events, resp::serialize::Serialize};
use log::{debug, error, info};

const ACTIVE_EXPIRE_CYCLE_INTERVAL: std::time::Duration = std::time::Duration::from_millis(100);

pub struct Server {
    pub config: Config,
    pub clients: HashMap<RawFd, Client>,
    pub event_loop: EventLoop,
    pub listener_fd: RawFd,
    pub commands: HashMap<&'static str, crate::command::Command>,
    pub db: DB,                                // Simple in-memory key-value store
    pub last_expire_check: std::time::Instant, // For periodic expiration checks
}

impl Server {
    pub fn new(config: Config, listener: TcpListener) -> Self {
        let listener_fd = listener.as_raw_fd();
        listener.set_nonblocking(true).unwrap();
        let commands = build_command_table();
        let event_loop = EventLoop::new(listener);
        Server {
            config,
            clients: HashMap::new(),
            event_loop,
            listener_fd,
            commands,
            db: DB::new(),
            last_expire_check: std::time::Instant::now(),
        }
    }

    pub fn run(&mut self) {
        debug!("Event loop started, stop: {}", self.event_loop.stop);
        while !self.event_loop.stop {
            self.process_events();
        }
    }

    fn process_events(&mut self) {
        for event in self.event_loop.poll() {
            match event {
                Events::Readable(fd) if fd == self.listener_fd => {
                    debug!("Processing accept event for fd {}", fd);
                    self.accept(fd);
                }
                Events::Readable(fd) => {
                    debug!("Processing read event for fd {}", fd);
                    Server::read_from_client(self, fd);
                }
                Events::Writable(fd) => {
                    debug!("Processing write event for fd {}", fd);
                    Server::write_to_client(self, fd);
                }
            }
        }

        // Clean up closed clients
        let closed_fds: Vec<RawFd> = self
            .clients
            .iter()
            .filter_map(|(&fd, client)| if client.closed { Some(fd) } else { None })
            .collect();

        for fd in closed_fds {
            self.close_client(fd);
            debug!("Closed connection with fd {}", fd);
        }

        if self.last_expire_check.elapsed() >= ACTIVE_EXPIRE_CYCLE_INTERVAL {
            self.db.clean_expired_keys();
            self.last_expire_check = std::time::Instant::now();
        }
    }

    fn close_client(&mut self, fd: RawFd) {
        self.event_loop.delete_ae_event(fd, true, true);
        self.clients.remove(&fd);
    }

    pub fn accept(&mut self, _fd: RawFd) {
        loop {
            match self.event_loop.listener.accept() {
                Ok((stream, addr)) => {
                    info!("accepted connection from {}", addr);
                    stream.set_nonblocking(true).unwrap();
                    let client = Client::new(stream);
                    let cfd = client.fd;
                    self.clients.insert(cfd, client);
                    self.event_loop
                        .create_file_event(cfd, Some(Server::read_from_client), None);
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    // No more connections to accept
                    break;
                }
                Err(e) => {
                    error!("error accepting connection: {}", e);
                    break;
                }
            }
        }
    }

    pub fn read_from_client(&mut self, fd: RawFd) {
        let client = match self.clients.get_mut(&fd) {
            Some(c) => c,
            None => {
                error!("client with fd {} not found", fd);
                return;
            }
        };
        let parsed_cmds = client.get_parsed_cmds();

        for cmd in parsed_cmds {
            let response = self.dispatch(fd, cmd);

            let serialized = response.serialize();

            // Queue response
            let client = self.clients.get_mut(&fd).unwrap();
            client.write_buffer.extend_from_slice(&serialized);
        }

        // Enable write event once
        if let Some(client) = self.clients.get(&fd)
            && !client.write_buffer.is_empty()
        {
            self.event_loop
                .create_file_event(fd, None, Some(Server::write_to_client));
        }
    }

    pub fn write_to_client(&mut self, fd: RawFd) {
        let client = match self.clients.get_mut(&fd) {
            Some(c) => c,
            None => {
                error!("client with fd {} not found", fd);
                return;
            }
        };

        if client.write_buffer.is_empty() {
            self.event_loop.delete_ae_event(fd, false, true);
            return;
        }

        match client.stream.write(&client.write_buffer) {
            Ok(n) => {
                client.write_buffer.drain(0..n);
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                // No more data can be written right now
            }
            Err(e) => {
                error!("error writing to client with fd {}: {}", fd, e);
                client.closed = true;
            }
        }
    }

    fn dispatch(&mut self, client_fd: RawFd, cmd: RESPValue) -> RESPValue {
        let client = self.clients.get_mut(&client_fd).unwrap();
        let mut items = match cmd {
            RESPValue::Array(items) => items,
            _ => return RESPValue::Error("ERR expected array of command".to_string()),
        };

        let name = match items.remove(0) {
            RESPValue::BulkString(bytes) => String::from_utf8_lossy(&bytes).to_ascii_uppercase(),
            _ => return RESPValue::Error("ERR expected bulk string command".to_string()),
        };

        let cmd_def = match self.commands.get(name.as_str()) {
            Some(cmd) => cmd,
            None => return RESPValue::Error(format!("ERR unknown command '{}'", name)),
        };

        // auth needed
        if !client.authenticated && cmd_def.flags.contains(CommandFlags::NEEDS_AUTH) {
            return RESPValue::Error("NOAUTH Authentication required.".to_string());
        }

        let argc = items.len() + 1; // +1 for command name

        if cmd_def.arity > 0 {
            if argc != cmd_def.arity as usize {
                return RESPValue::Error(format!(
                    "ERR wrong number of arguments for '{}' command",
                    name
                ));
            }
        } else if argc < (-cmd_def.arity) as usize {
            return RESPValue::Error(format!(
                "ERR wrong number of arguments for '{}' command",
                name
            ));
        }

        let mut ctx = crate::command::CommandCtx {
            config: &self.config,
            client,
            args: items,
            db: &mut self.db,
        };

        (cmd_def.handler)(&mut ctx)
    }
}
