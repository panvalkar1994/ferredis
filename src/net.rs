use std::net::{TcpListener};
use std::io;
use std::os::fd::AsRawFd;
use log::info;

use crate::ae::EventLoop;
use crate::client::{accept_tcp_handler};
use crate::config::Config;

pub fn run(el: &mut EventLoop) -> io::Result<()> {
    let config = Config::load();
    let version = env!("CARGO_PKG_VERSION");
    info!("Starting Redis server version {} on {}:{}", version, config.address, config.port);
    let listener = TcpListener::bind(format!("{}:{}", config.address, config.port))?;
    listener.set_nonblocking(true)?;
    let fd = listener.as_raw_fd();
    el.create_ae_event(fd, Some(accept_tcp_handler), None);
    info!("Redis server version {} is running on {}:{}", version, config.address, config.port);
    std::mem::forget(listener);
    el.run();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpStream;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn accepts_tcp_connections() {
        // Start server in background thread
        thread::spawn(|| {
            let mut ae = EventLoop::new();
            run(&mut ae).unwrap();
        });

        // Give server time to start
        thread::sleep(Duration::from_millis(100));

        // Try connecting
        let config = Config::new();
        let addr = format!("{}:{}", config.address, config.port);
        let stream = TcpStream::connect(addr);

        assert!(
            stream.is_ok(),
            "Client should be able to connect to the server"
        );
    }
}
