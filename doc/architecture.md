# Architecture

## System Overview

Redis-Rust follows a single-threaded, event-driven architecture similar to the original Redis design. This provides simplicity and eliminates the need for synchronization primitives.

```
                    ┌─────────────────────────────────────────┐
                    │              Main Process               │
                    │                                         │
 TCP Connection ────►  ┌─────────────┐                       │
                    │  │ TCP Listener│                       │
                    │  └──────┬──────┘                       │
                    │         │                              │
                    │         ▼                              │
                    │  ┌─────────────┐    ┌──────────────┐  │
                    │  │ Event Loop  │◄───│ File Events  │  │
                    │  │   (ae.rs)   │    │ (read/write) │  │
                    │  └──────┬──────┘    └──────────────┘  │
                    │         │                              │
                    │         ▼                              │
                    │  ┌─────────────┐    ┌──────────────┐  │
                    │  │   Server    │◄───│   Clients    │  │
                    │  │ (server.rs) │    │ (client.rs)  │  │
                    │  └──────┬──────┘    └──────────────┘  │
                    │         │                              │
                    │         ▼                              │
                    │  ┌─────────────┐    ┌──────────────┐  │
                    │  │  Commands   │◄───│     DB       │  │
                    │  │ (command/)  │    │   (db.rs)    │  │
                    │  └─────────────┘    └──────────────┘  │
                    │                                         │
                    └─────────────────────────────────────────┘
```

## Module Architecture

### Entry Point (`main.rs`)

```rust
fn main() {
    // 1. Initialize logging
    env_logger::init();
    
    // 2. Load configuration
    let config = Config::load();
    
    // 3. Create TCP listener
    let listener = TcpListener::bind(...);
    
    // 4. Initialize server
    let mut server = Server::new(config, listener);
    
    // 5. Register accept handler
    server.event_loop.create_file_event(...);
    
    // 6. Run event loop
    server.run();
}
```

### Server (`server.rs`)

The `Server` struct is the central component:

```rust
pub struct Server {
    pub config: Config,                                // Configuration
    pub clients: HashMap<RawFd, Client>,               // Connected clients
    pub event_loop: EventLoop,                         // I/O event loop
    pub listener_fd: RawFd,                            // Listener file descriptor
    pub commands: HashMap<&'static str, Command>,      // Command table
    pub db: DB,                                        // In-memory database
    pub last_expire_check: std::time::Instant,         // For periodic cleanup
}
```

**Key methods**:
- `new()` - Initialize server with configuration
- `run()` - Main event loop
- `process_events()` - Handle I/O events
- `accept()` - Accept new connections
- `read_from_client()` - Read and parse commands
- `write_to_client()` - Send responses
- `dispatch()` - Route commands to handlers

### Event Loop (`ae.rs`)

Custom implementation using POSIX `select()`:

```rust
pub struct EventLoop {
    pub file_events: HashMap<RawFd, FileEvent>,
    pub stop: bool,
    pub listener: TcpListener,
}

pub struct FileEvent {
    pub readable: Option<FileCallback>,
    pub writable: Option<FileCallback>,
}
```

**Event flow**:
1. `poll()` calls `select()` with registered file descriptors
2. Returns list of `Events` (Readable or Writable)
3. Server processes each event by calling registered callbacks

### Client (`client.rs`)

Manages individual client connections:

```rust
pub struct Client {
    pub fd: RawFd,              // File descriptor
    pub stream: TcpStream,      // TCP stream
    pub read_buffer: Vec<u8>,   // Incoming data buffer
    pub write_buffer: Vec<u8>,  // Outgoing data buffer
    pub closed: bool,           // Connection state
    pub parser: Parser,         // RESP parser state
    pub authenticated: bool,    // Auth state
}
```

### Database (`db.rs`)

Simple in-memory key-value store:

```rust
pub struct DB {
    data: HashMap<String, Entry>,
}

struct Entry {
    pub value: Value,
    expires_at: Option<Instant>,
}

pub enum Value {
    String(String),
    Integer(i64),
    Any,
}
```

**TTL handling**:
- Lazy expiration: Keys checked on access
- Active expiration: Periodic cleanup every 100ms

### Command System (`command/`)

#### Command Definition

```rust
pub struct Command {
    pub name: &'static str,
    pub arity: i32,            // Positive: exact, Negative: minimum
    pub flags: CommandFlags,   // NEEDS_DB, NEEDS_AUTH, ADMIN
    pub handler: CommandFn,
}

pub struct CommandCtx<'c> {
    pub config: &'c Config,
    pub client: &'c mut Client,
    pub args: Vec<RESPValue>,
    pub db: &'c mut DB,
}

pub type CommandFn = fn(&mut CommandCtx) -> RESPValue;
```

#### Command Registration

Using the `redis_commands!` macro:

```rust
redis_commands! {
    SET {
        arity: -3,
        flags: [NEEDS_DB, NEEDS_AUTH],
        handler: handle_set,
    }
    GET {
        arity: 2,
        flags: [NEEDS_DB, NEEDS_AUTH],
        handler: handle_get,
    }
    // ...
}
```

### RESP Protocol (`resp/`)

Implementation of Redis Serialization Protocol:

```rust
pub enum RESPValue {
    SimpleString(String),  // +OK\r\n
    BulkString(Vec<u8>),   // $5\r\nhello\r\n
    Array(Vec<RESPValue>), // *2\r\n...
    Integer(i64),          // :1000\r\n
    Error(String),         // -ERR message\r\n
    Null,                  // $-1\r\n
}
```

## Request Processing Flow

```
1. Client sends: *3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n

2. EventLoop detects readable event on client fd

3. Server::read_from_client() called
   │
   ├── Client reads from socket into read_buffer
   │
   ├── Parser.parse() extracts RESPValue::Array([
   │       RESPValue::BulkString("SET"),
   │       RESPValue::BulkString("key"),
   │       RESPValue::BulkString("value")
   │   ])
   │
   └── Server::dispatch() called
       │
       ├── Extract command name: "SET"
       │
       ├── Look up command in table
       │
       ├── Validate arity and flags
       │
       ├── Create CommandCtx
       │
       └── Call handle_set(&mut ctx)
           │
           ├── Parse arguments
           │
           ├── db.insert("key", Value::String("value"))
           │
           └── Return RESPValue::SimpleString("OK")

4. Response serialized: +OK\r\n

5. Response added to client write_buffer

6. EventLoop creates writable event for client fd

7. Server::write_to_client() sends response
```

## Memory Layout

```
┌───────────────────────────────────────────────────────────┐
│                          Server                           │
├───────────────────────────────────────────────────────────┤
│  config: Config                                           │
│    ├── address: String                                    │
│    ├── port: u16                                          │
│    └── requirepass: Option<String>                        │
├───────────────────────────────────────────────────────────┤
│  clients: HashMap<RawFd, Client>                          │
│    └── Client                                             │
│        ├── fd: RawFd                                      │
│        ├── stream: TcpStream                              │
│        ├── read_buffer: Vec<u8>                           │
│        ├── write_buffer: Vec<u8>                          │
│        ├── closed: bool                                   │
│        ├── parser: Parser                                 │
│        └── authenticated: bool                            │
├───────────────────────────────────────────────────────────┤
│  event_loop: EventLoop                                    │
│    ├── file_events: HashMap<RawFd, FileEvent>             │
│    ├── stop: bool                                         │
│    └── listener: TcpListener                              │
├───────────────────────────────────────────────────────────┤
│  listener_fd: RawFd                                       │
├───────────────────────────────────────────────────────────┤
│  commands: HashMap<&'static str, Command>                 │
├───────────────────────────────────────────────────────────┤
│  db: DB                                                   │
│    └── data: HashMap<String, Entry>                       │
│        └── Entry                                          │
│            ├── value: Value                               │
│            └── expires_at: Option<Instant>                │
├───────────────────────────────────────────────────────────┤
│  last_expire_check: std::time::Instant                    │
└───────────────────────────────────────────────────────────┘
```

## Error Handling

- **Connection errors**: Client marked as closed, cleaned up on next event cycle
- **Parse errors**: Error response sent to client
- **Command errors**: RESP Error returned (e.g., `ERR unknown command`)
- **Type errors**: WRONGTYPE error for operations on wrong value types

## Future Architecture Considerations

1. **Multi-threading**: Worker threads for CPU-bound operations
2. **Persistence**: RDB snapshots, AOF logging
3. **Cluster support**: Sharding and replication
4. **Pub/Sub**: Message publishing and subscription
5. **Lua scripting**: EVAL command support
