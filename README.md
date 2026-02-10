# Ferredis

A lightweight Redis server implementation written in Rust, named after Ferris the crab 🦀. This project implements core Redis functionality including the RESP protocol, command processing, key-value storage with TTL support, and authentication.

## Quick Start

```bash
# Build the project
cargo build --release

# Run the server (uses redis.conf if available)
RUST_LOG=info cargo run

# Connect using redis-cli
redis-cli -p 6381
```

## Features

- **RESP Protocol**: Full implementation of Redis Serialization Protocol (RESP)
- **String Operations**: GET, SET with options (EX, PX, EXAT, PXAT, NX, XX)
- **Numeric Operations**: INCR, DECR, INCRBY, DECRBY
- **Key Operations**: DEL, EXISTS, TTL, PTTL, EXPIRE, PEXPIRE, PERSIST
- **Authentication**: Password-based authentication via AUTH command
- **Server Commands**: PING, TIME
- **TTL Support**: Key expiration with automatic cleanup
- **Event-Driven I/O**: Non-blocking I/O using select-based event loop

## Project Structure

```
ferredis/
├── Cargo.toml           # Project configuration
├── redis.conf           # Server configuration file
├── doc/                 # Documentation
└── src/
    ├── main.rs          # Entry point
    ├── server.rs        # Server implementation
    ├── client.rs        # Client connection handling
    ├── config.rs        # Configuration loading
    ├── db.rs            # In-memory database
    ├── ae.rs            # Event loop (async events)
    ├── command/         # Command implementations
    │   ├── mod.rs       # Command module and types
    │   ├── table.rs     # Command registration
    │   ├── auth.rs      # AUTH command
    │   ├── ping.rs      # PING command
    │   ├── server.rs    # TIME command
    │   ├── string.rs    # GET, SET commands
    │   ├── keys.rs      # DEL, EXISTS, TTL, etc.
    │   └── numeric.rs   # INCR, DECR, etc.
    └── resp/            # RESP protocol
        ├── mod.rs       # RESP module
        ├── parser.rs    # RESP parser
        ├── serialize.rs # RESP serialization
        └── value.rs     # RESP value types
```

## Documentation

See the [doc/](./doc/) folder for detailed documentation:

- [Overview](./doc/overview.md) - Project architecture and design
- [Getting Started](./doc/getting-started.md) - Installation and quick start guide
- [Configuration](./doc/configuration.md) - Server configuration options
- [Commands](./doc/commands.md) - Supported Redis commands
- [Architecture](./doc/architecture.md) - Detailed system architecture
- [RESP Protocol](./doc/resp-protocol.md) - Redis Serialization Protocol implementation

## Version

Current version: 0.1.0

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.