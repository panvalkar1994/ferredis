use std::{
    io::Read,
    net::TcpStream,
    os::fd::{AsRawFd, RawFd},
};

use log::{debug, error, info};

use crate::resp::{ParseResult, Parser, RESPValue};

pub struct Client {
    pub fd: RawFd,
    pub stream: TcpStream,
    pub read_buffer: Vec<u8>,
    pub write_buffer: Vec<u8>,
    pub closed: bool,
    pub parser: Parser,
    pub authenticated: bool,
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
            authenticated: false,
        }
    }

    pub fn get_parsed_cmds(&mut self) -> Vec<RESPValue> {
        let mut buf = [0u8; 1024];
        let mut parsed_cmds = Vec::new();
        match self.stream.read(&mut buf) {
            Ok(0) => {
                info!("client with fd {} closed connection", self.fd);
                self.closed = true;
            }
            Ok(n) => {
                self.read_buffer.extend_from_slice(&buf[..n]);
                loop {
                    match self.parser.parse(&mut self.read_buffer) {
                        ParseResult::Complete(cmd) => {
                            debug!("parsed command from client with fd {}: {:?}", self.fd, cmd);
                            parsed_cmds.push(cmd);
                        }
                        ParseResult::Incomplete => break,
                        ParseResult::Error(e) => {
                            error!(
                                "error parsing command from client with fd {}: {}",
                                self.fd, e
                            );
                            self.closed = true;
                            return parsed_cmds;
                        }
                    }
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                // No more data to read
            }
            Err(e) => {
                error!("error reading from client with fd {}: {}", self.fd, e);
                self.closed = true;
            }
        }
        parsed_cmds
    }
}
