use std::{
    collections::HashMap,
    io::Write,
    net::TcpListener,
    os::fd::{AsRawFd, RawFd},
};

use crate::{ae::EventLoop, client::Client, command::handle_ping, config::Config, resp::RESPValue};
use crate::{ae::Events, resp::serialize::Serialize};
use log::{debug, error, info};
pub struct Server {
    pub config: Config,
    pub clients: HashMap<RawFd, Client>,
    pub event_loop: EventLoop,
    pub listener_fd: RawFd,
}

impl Server {
    pub fn new(config: Config, listener: TcpListener) -> Self {
        let listener_fd = listener.as_raw_fd();
        listener.set_nonblocking(true).unwrap();
        let event_loop = EventLoop::new(listener);
        Server {
            config,
            clients: HashMap::new(),
            event_loop,
            listener_fd,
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
            let client = self.clients.get_mut(&fd).unwrap();
            let config = &self.config;
            let response = Server::handle_command(config, client, cmd);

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

    pub fn handle_command(
        config: &Config,
        client: &mut Client,
        cmd: crate::resp::RESPValue,
    ) -> crate::resp::RESPValue {
        match cmd {
            RESPValue::Array(mut items) => {
                if items.is_empty() {
                    return RESPValue::Error("ERR empty command".to_string());
                }
                let command = match items.remove(0) {
                    RESPValue::BulkString(bytes) => {
                        String::from_utf8_lossy(&bytes).to_ascii_uppercase()
                    }
                    _ => return RESPValue::Error("ERR expected bulk string command".to_string()),
                };
                match command.as_str() {
                    "PING" => handle_ping(items),
                    "AUTH" => Server::handle_auth(config, client, items),
                    _ => RESPValue::Error(format!("ERR unknown command '{}'", command)),
                }
            }
            _ => RESPValue::Error("ERR expected array of command".to_string()),
        }
        // Placeholder for command handling logic
    }

    fn handle_auth(config: &Config, client: &mut Client, items: Vec<RESPValue>) -> RESPValue {
        if items.len() != 1 {
            return RESPValue::Error(
                "ERR wrong number of arguments for 'AUTH' command".to_string(),
            );
        }
        match &items[0] {
            RESPValue::BulkString(bytes) => {
                let password = String::from_utf8_lossy(bytes);
                if let Some(ref required_pass) = config.requirepass {
                    if password == *required_pass {
                        client.authenticated = true;
                        RESPValue::SimpleString("OK".to_string())
                    } else {
                        RESPValue::Error("ERR invalid password".to_string())
                    }
                } else {
                    RESPValue::Error("ERR no password is set".to_string())
                }
            }
            _ => RESPValue::Error(
                "ERR argument for 'AUTH' must be bulk string or simple string".to_string(),
            ),
        }
    }
}
