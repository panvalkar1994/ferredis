# Configuration

## Configuration File

The server reads configuration from a `redis.conf` file in the current working directory. If the file is not found or cannot be parsed, default values are used.

## Configuration Options

### Network Settings

#### bind

Specifies the IP address the server binds to.

- **Type**: String (IP address)
- **Default**: `127.0.0.1`
- **Example**: `bind 0.0.0.0` (listen on all interfaces)

```properties
bind 127.0.0.1
```

#### port

Specifies the TCP port the server listens on.

- **Type**: Integer (1-65535)
- **Default**: `6380`

```properties
port 6381
```

### Security Settings

#### requirepass

Sets a password that clients must use to authenticate before executing commands.

- **Type**: String
- **Default**: (none - no authentication required)

```properties
requirepass mysecretpassword
```

When set, clients must authenticate using the `AUTH` command before executing any commands that require authentication (commands with `NEEDS_AUTH` flag).

## Example Configuration

```properties
# Redis-Rust configuration file

# Network configuration
# Bind to localhost only (default)
bind 127.0.0.1

# Listen on port 6381
port 6381

# Security configuration
# Require password authentication
requirepass mysecretpassword
```

## Configuration Loading

The configuration is loaded in the following order:

1. Default values are set
2. If `redis.conf` exists in the current directory, it is parsed
3. Each line is processed:
   - Empty lines are skipped
   - Lines starting with `#` are treated as comments
   - Key-value pairs are parsed (whitespace-separated)
   - Unknown keys are ignored

### Code Structure

The configuration is handled by the `Config` struct in `src/config.rs`:

```rust
pub struct Config {
    pub address: String,      // Bind address
    pub port: u16,            // Listen port
    pub requirepass: Option<String>,  // Optional password
}
```

## Programmatic Configuration

You can also configure the server programmatically:

```rust
use redis_rust::config::Config;

let config = Config::new()
    .with_address("0.0.0.0".to_string())
    .with_port(6379);
```

## Environment Variables

Currently, the server does not support environment variable configuration. All configuration must be done via the `redis.conf` file.

## Future Configuration Options

The following options may be added in future versions:

- `maxclients` - Maximum number of simultaneous connections
- `timeout` - Client idle timeout
- `loglevel` - Logging verbosity
- `logfile` - Log file path
- `databases` - Number of databases
- `maxmemory` - Memory limit
