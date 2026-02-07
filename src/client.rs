use std::{
    io::Read, net::{TcpListener, TcpStream}, os::fd::{AsRawFd, FromRawFd, RawFd}
};

pub struct Client {
    pub fd: RawFd,
    pub stream: TcpStream,
    pub read_buffer: Vec<u8>,
    pub closed: bool,
}

impl Client {
    pub fn new(stream: TcpStream) -> Self {
        let fd = stream.as_raw_fd();
        Client {
            fd,
            stream,
            read_buffer: Vec::with_capacity(1024),
            closed: false,
        }
    }
}

pub fn accept_tcp_handler(el: &mut crate::ae::EventLoop, fd: RawFd) {
    let listener = unsafe { TcpListener::from_raw_fd(fd) };
    loop {
        match listener.accept() {
            Ok((stream, addr)) => {
                println!("accepted connection from {}", addr);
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
                eprintln!("error accepting connection: {}", e);
                break;
            }
        }
    }

    std::mem::forget(listener);
}

pub fn read_from_client(el: &mut crate::ae::EventLoop, fd: RawFd) {
    let client = match el.clients.get_mut(&fd) {
        Some(c) => c,
        None => {
            eprintln!("client with fd {} not found", fd);
            return;
        }
    };

    let mut buf = [0u8; 1024];
    match client.stream.read(&mut buf) {
        Ok(0) => {
            println!("client with fd {} closed connection", fd);
            client.closed = true;
        },
        Ok(n) => {
            println!("read {} bytes from client with fd {}", n, fd);
            client.read_buffer.extend_from_slice(&buf[..n]);
            println!("msg: {}", String::from_utf8_lossy(&client.read_buffer));
        }
        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            // No more data to read
        },
        Err(e) => {
            eprintln!("error reading from client with fd {}: {}", fd, e);
            client.closed = true;
        }
    }

}
