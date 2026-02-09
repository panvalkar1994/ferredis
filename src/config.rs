use std::fs;
use std::io;
use std::path::Path;

pub struct Config {
    pub address: String,
    pub port: u16,
    pub requirepass: Option<String>,
}

impl Config {
    pub fn new() -> Self {
        Config {
            address: "127.0.0.1".to_string(),
            port: 6380,
            requirepass: None,
        }
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let contents = fs::read_to_string(path)?;
        let mut config = Config::new();

        for line in contents.lines() {
            let line = line.trim();

            // Skip empty lines and comments
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // Parse key-value pairs
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                match parts[0] {
                    "bind" => {
                        config.address = parts[1].to_string();
                    }
                    "port" => {
                        if let Ok(port) = parts[1].parse::<u16>() {
                            config.port = port;
                        }
                    }
                    "requirepass" => {
                        config.requirepass = Some(parts[1].to_string());
                    }
                    _ => {
                        // Ignore unknown configuration options
                    }
                }
            }
        }

        Ok(config)
    }

    pub fn load() -> Self {
        // Try to load from redis.conf, otherwise use defaults
        Config::from_file("redis.conf").unwrap_or_else(|_| Config::new())
    }

    pub fn with_address(mut self, address: String) -> Self {
        self.address = address;
        self
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}
