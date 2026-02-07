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
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

    #[test]
    #[ignore] // Integration test - requires network and spawns background thread
    fn accepts_tcp_connections() {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_flag_clone = stop_flag.clone();

        // Start server in background thread
        let server_thread = thread::spawn(move || {
            let mut ae = EventLoop::new();
            let config = Config::new().with_port(16380); // Use different port for testing
            let version = env!("CARGO_PKG_VERSION");
            info!("Starting test Redis server version {} on {}:{}", version, config.address, config.port);
            let listener = TcpListener::bind(format!("{}:{}", config.address, config.port)).unwrap();
            listener.set_nonblocking(true).unwrap();
            let fd = listener.as_raw_fd();
            ae.create_ae_event(fd, Some(accept_tcp_handler), None);
            std::mem::forget(listener);
            
            // Run until stop flag is set (simplified for test)
            while !stop_flag_clone.load(Ordering::Relaxed) {
                ae.process_events();
                thread::sleep(Duration::from_millis(10));
            }
        });

        // Give server time to start
        thread::sleep(Duration::from_millis(200));

        // Try connecting
        let addr = "127.0.0.1:16380";
        let stream = TcpStream::connect(addr);

        assert!(
            stream.is_ok(),
            "Client should be able to connect to the server"
        );

        // Cleanup: signal server to stop
        stop_flag.store(true, Ordering::Relaxed);
        let _ = server_thread.join();
    }
}
