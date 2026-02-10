# Getting Started

## Prerequisites

- **Rust**: Version 1.82+ (edition 2024)
- **Cargo**: Included with Rust installation

### Installing Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Building the Project

### Debug Build

```bash
cargo build
```

### Release Build

```bash
cargo build --release
```

## Running the Server

### Basic Usage

```bash
# Run with default settings
cargo run

# Run with logging enabled
RUST_LOG=info cargo run

# Run with debug logging
RUST_LOG=debug cargo run
```

### Release Mode

```bash
# Run the release binary
./target/release/redis-rust

# Or with cargo
cargo run --release
```

## Configuration

The server looks for `redis.conf` in the current directory. If not found, it uses default settings.

### Default Configuration

| Setting | Default Value |
|---------|---------------|
| bind | 127.0.0.1 |
| port | 6380 |
| requirepass | (none) |

### Example Configuration File

```properties
# redis.conf
bind 127.0.0.1
port 6381
requirepass mysecretpassword
```

See [Configuration](./configuration.md) for detailed options.

## Connecting to the Server

### Using redis-cli

```bash
# Connect without authentication
redis-cli -p 6381

# With authentication
redis-cli -p 6381 -a mysecretpassword
```

### Basic Commands

```bash
# Test connection
127.0.0.1:6381> PING
PONG

# Authenticate (if password is set)
127.0.0.1:6381> AUTH mysecretpassword
OK

# Set a key
127.0.0.1:6381> SET mykey "Hello"
OK

# Get a key
127.0.0.1:6381> GET mykey
"Hello"

# Set with expiration (10 seconds)
127.0.0.1:6381> SET tempkey "temporary" EX 10
OK

# Check remaining time
127.0.0.1:6381> TTL tempkey
(integer) 8

# Delete a key
127.0.0.1:6381> DEL mykey
(integer) 1
```

## Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_parse_simple_string
```

## Development

### Project Structure

```
src/
├── main.rs          # Entry point
├── server.rs        # Server logic
├── client.rs        # Client handling
├── config.rs        # Configuration
├── db.rs            # Database
├── ae.rs            # Event loop
├── command/         # Commands
│   └── ...
└── resp/            # RESP protocol
    └── ...
```

### Adding a New Command

1. Create or modify a file in `src/command/`
2. Implement the handler function:
   ```rust
   pub fn handle_mycommand(ctx: &mut CommandCtx) -> RESPValue {
       // Implementation
   }
   ```
3. Export the handler in `src/command/mod.rs`
4. Register the command in `src/command/table.rs`:
   ```rust
   MYCOMMAND {
       arity: 2,
       flags: [NEEDS_DB, NEEDS_AUTH],
       handler: handle_mycommand,
   }
   ```

### Logging

The server uses `env_logger` for logging. Set the `RUST_LOG` environment variable to control log levels:

```bash
# Info level (recommended for production)
RUST_LOG=info cargo run

# Debug level (verbose)
RUST_LOG=debug cargo run

# Trace level (very verbose)
RUST_LOG=trace cargo run
```
