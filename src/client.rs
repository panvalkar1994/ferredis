use crate::command::handle_command;
use crate::resp::{ParseResult, Parser, Serialize};
use log::{debug, error, info};
use std::{
    io::{Read, Write},
    net::TcpStream,
    os::fd::{AsRawFd, RawFd},
};

pub struct Client {
    pub fd: RawFd,
    pub stream: TcpStream,
    pub read_buffer: Vec<u8>,
    pub write_buffer: Vec<u8>,
    pub closed: bool,
    pub parser: Parser,
}

impl Client {
    pub fn new(stream: TcpStream) -> Self {
        let fd = stream.as_raw_fd();
        Client {
            fd,
            stream,
            read_buffer: Vec::with_capacity(1024),
            write_buffer: Vec::with_capacity(1024),
            closed: false,
            parser: Parser::new(),
        }
    }
}

pub fn accept_tcp_handler(el: &mut crate::ae::EventLoop, _fd: RawFd) {
    loop {
        match el.listener.accept() {
            Ok((stream, addr)) => {
                info!("accepted connection from {}", addr);
                stream.set_nonblocking(true).unwrap();
                let client = Client::new(stream);
                let cfd = client.fd;
                el.clients.insert(cfd, client);
                el.create_file_event(cfd, Some(read_from_client), None);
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

pub fn read_from_client(el: &mut crate::ae::EventLoop, fd: RawFd) {
    let client = match el.clients.get_mut(&fd) {
        Some(c) => c,
        None => {
            error!("client with fd {} not found", fd);
            return;
        }
    };

    let mut buf = [0u8; 1024];
    match client.stream.read(&mut buf) {
        Ok(0) => {
            info!("client with fd {} closed connection", fd);
            client.closed = true;
        }
        Ok(n) => {
            client.read_buffer.extend_from_slice(&buf[..n]);
            loop {
                match client.parser.parse(&mut client.read_buffer) {
                    ParseResult::Complete(cmd) => {
                        debug!("parsed command from client with fd {}: {:?}", fd, cmd);
                        let response = handle_command(cmd);
                        client.write_buffer.extend_from_slice(&response.serialize());
                    }
                    ParseResult::Incomplete => break,
                    ParseResult::Error(e) => {
                        error!("error parsing command from client with fd {}: {}", fd, e);
                        client.closed = true;
                        return;
                    }
                }
            }
            el.create_file_event(fd, None, Some(write_to_client));
        }
        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            // No more data to read
        }
        Err(e) => {
            error!("error reading from client with fd {}: {}", fd, e);
            client.closed = true;
        }
    }
}

pub fn write_to_client(el: &mut crate::ae::EventLoop, fd: RawFd) {
    let client = match el.clients.get_mut(&fd) {
        Some(c) => c,
        None => {
            error!("client with fd {} not found", fd);
            return;
        }
    };

    if client.write_buffer.is_empty() {
        el.delete_ae_event(fd, false, true);
        return;
    }

    match client.stream.write(&client.write_buffer) {
        Ok(n) => {
            debug!("wrote {} bytes to client with fd {}", n, fd);
            client.write_buffer.drain(..n);
            if client.write_buffer.is_empty() {
                el.delete_ae_event(fd, false, true);
            }
        }
        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            // Can't write right now, will try again later
        }
        Err(e) => {
            error!("error writing to client with fd {}: {}", fd, e);
            client.closed = true;
        }
    }
}
