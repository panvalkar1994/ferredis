use std::net::TcpListener;

use log::info;

use crate::{config::Config, server::Server};

mod ae;
mod client;
mod command;
mod config;
mod db;
mod resp;
mod server;

fn main() {
    env_logger::init();
    let config = Config::load();
    let version = env!("CARGO_PKG_VERSION");
    info!(
        "Starting Redis server version {} on {}:{}",
        version, config.address, config.port
    );
    let listener = TcpListener::bind(format!("{}:{}", config.address, config.port)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut server = server::Server::new(config, listener);
    server
        .event_loop
        .create_file_event(server.listener_fd, Some(Server::accept), None);
    server.run();
}
