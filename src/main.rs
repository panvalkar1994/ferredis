use crate::net::run;

mod net;
mod ae;
mod client;
mod config;

fn main() {
    let mut ae = ae::EventLoop::new();
    let _ = run(&mut ae);
}
