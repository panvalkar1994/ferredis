use crate::net::run;
use env_logger;

mod net;
mod ae;
mod client;
mod config;
mod resp;

fn main() {
    env_logger::init();
    let mut ae = ae::EventLoop::new();
    let _ = run(&mut ae);
}
