use std::{net::TcpListener, os::fd::AsRawFd};

use log::info;

use crate::{client::accept_tcp_handler, config::Config};

mod ae;
mod client;
mod command;
mod config;
mod resp;

fn main() {
    env_logger::init();
    let config = Config::load();
    let version = env!("CARGO_PKG_VERSION");
    info!(
        "Starting Redis server version {} on {}:{}",
        version, config.address, config.port
    );
    let listener = TcpListener::bind(format!("{}:{}", config.address, config.port)).unwrap();
    let fd = listener.as_raw_fd();
    listener.set_nonblocking(true).unwrap();
    let mut ae = ae::EventLoop::new(listener);
    ae.create_file_event(fd, Some(accept_tcp_handler), None);
    ae.run();
}
