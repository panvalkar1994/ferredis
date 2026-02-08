use log::{debug, error};
use std::{collections::HashMap, net::TcpListener, os::fd::RawFd};

use crate::client::Client;

#[repr(C)]
struct FdSet {
    bits: [u64; 16], // 1024 bits
}

#[repr(C)]
struct TimeVal {
    tv_sec: i64,
    tv_usec: i64,
}

unsafe extern "C" {
    unsafe fn select(
        nfds: i32,
        readfds: *mut FdSet,
        writefds: *mut FdSet,
        exceptfds: *mut FdSet,
        timeout: *mut TimeVal,
    ) -> i32;
}

impl FdSet {
    fn new() -> Self {
        FdSet { bits: [0; 16] }
    }

    fn set(&mut self, fd: RawFd) {
        let idx = (fd / 64) as usize;
        let bit = fd % 64;
        self.bits[idx] |= 1 << bit;
    }

    fn clear(&mut self, fd: RawFd) {
        let idx = (fd / 64) as usize;
        let bit = fd % 64;
        self.bits[idx] &= !(1 << bit);
    }

    fn is_set(&self, fd: RawFd) -> bool {
        let idx = (fd / 64) as usize;
        let bit = fd % 64;
        (self.bits[idx] & (1 << bit)) != 0
    }
}

pub type FileCallback = fn(&mut EventLoop, RawFd);

#[derive(Default)]
pub struct FileEvent {
    pub readable: Option<FileCallback>,
    pub writable: Option<FileCallback>,
}

pub struct EventLoop {
    // Placeholder for event loop state
    pub file_events: HashMap<RawFd, FileEvent>,
    pub clients: HashMap<RawFd, Client>,
    pub stop: bool,
    pub listener: TcpListener,
}

impl EventLoop {
    pub fn new(listener: TcpListener) -> Self {
        EventLoop {
            file_events: HashMap::new(),
            clients: HashMap::new(),
            stop: false,
            listener,
        }
    }

    pub fn create_ae_event(
        &mut self,
        fd: RawFd,
        readable: Option<FileCallback>,
        writable: Option<FileCallback>,
    ) {
        let fe = self.file_events.entry(fd).or_default();
        if readable.is_some() {
            fe.readable = readable;
        }
        if writable.is_some() {
            fe.writable = writable;
        }
    }

    pub fn create_file_event(
        &mut self,
        fd: RawFd,
        readable: Option<FileCallback>,
        writable: Option<FileCallback>,
    ) {
        self.create_ae_event(fd, readable, writable);
    }

    pub fn delete_ae_event(&mut self, fd: RawFd, readable: bool, writable: bool) {
        if let Some(fe) = self.file_events.get_mut(&fd) {
            if readable {
                fe.readable = None;
            }
            if writable {
                fe.writable = None;
            }
            if fe.readable.is_none() && fe.writable.is_none() {
                self.file_events.remove(&fd);
            }
        };
    }

    pub fn run(&mut self) {
        debug!("Event loop started, stop: {}", self.stop);
        while !self.stop {
            self.process_events();
        }
    }

    pub fn process_events(&mut self) {
        let mut read_fds = FdSet::new();
        let mut write_fds = FdSet::new();

        let mut max_fd: RawFd = 0;

        for (fd, fe) in &self.file_events {
            if fe.readable.is_some() {
                read_fds.set(*fd);
            }
            if fe.writable.is_some() {
                write_fds.set(*fd);
            }
            if *fd > max_fd {
                max_fd = *fd;
            }
        }

        let res = unsafe {
            select(
                max_fd + 1,
                &mut read_fds,
                &mut write_fds,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if res < 0 {
            error!("select error: {}", std::io::Error::last_os_error());
            return;
        }

        debug!("select returned {}, stop: {}", res, self.stop);

        let fds: Vec<RawFd> = self.file_events.keys().cloned().collect();
        debug!("Processing events for fds: {:?}", fds);
        for fd in fds {
            let (readable, writable) = match self.file_events.get(&fd) {
                Some(fe) => (fe.readable, fe.writable),
                None => continue,
            };
            if let Some(read_cb) = readable
                && read_fds.is_set(fd)
            {
                debug!("fd {} is readable", fd);
                read_cb(self, fd);
            }

            if let Some(write_cb) = writable
                && write_fds.is_set(fd)
            {
                debug!("fd {} is writable", fd);
                write_cb(self, fd);
            }
        }

        let closed = self
            .clients
            .iter()
            .filter(|(_, c)| c.closed)
            .map(|(fd, _)| *fd)
            .collect::<Vec<RawFd>>();
        for fd in closed {
            debug!("Cleaning up client {}", fd);
            // remove is done is delete_ae_event if both callbacks are None
            self.delete_ae_event(fd, true, true);
            self.clients.remove(&fd);
        }
    }
}
