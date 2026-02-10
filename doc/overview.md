# Overview

## What is Ferredis?

Ferredis is a lightweight implementation of a Redis-compatible server written in Rust, named after Ferris the crab 🦀. It provides core Redis functionality for learning purposes, development environments, or embedded use cases where a full Redis installation is not required.

## Design Goals

1. **Compatibility**: Implement the RESP protocol for compatibility with existing Redis clients
2. **Simplicity**: Focus on core functionality without unnecessary complexity
3. **Performance**: Use non-blocking I/O and efficient data structures
4. **Safety**: Leverage Rust's memory safety guarantees

## Core Components

### Server (`server.rs`)

The main server component that:
- Accepts client connections
- Manages the event loop
- Dispatches commands to handlers
- Handles client lifecycle

### Event Loop (`ae.rs`)

An event-driven I/O system using the `select()` system call:
- Non-blocking socket operations
- File descriptor monitoring for read/write events
- Periodic timer events for key expiration

### Client (`client.rs`)

Manages individual client connections:
- Read/write buffers
- RESP parsing state
- Authentication status

### Database (`db.rs`)

In-memory key-value store:
- HashMap-based storage
- Value types: String, Integer
- TTL (Time-To-Live) support
- Automatic expiration cleanup

### RESP Protocol (`resp/`)

Complete RESP implementation:
- Parser for incoming data
- Serializer for outgoing responses
- Support for all RESP data types

### Commands (`command/`)

Modular command system:
- Command registration via declarative macro
- Flag-based command attributes (NEEDS_DB, NEEDS_AUTH, ADMIN)
- Arity validation

## Data Flow

```
Client Connection
       │
       ▼
┌─────────────┐
│  EventLoop  │ ◀── select() monitors file descriptors
└─────────────┘
       │
       ▼ (readable event)
┌─────────────┐
│   Client    │ ◀── Read buffer, RESP parsing
└─────────────┘
       │
       ▼ (parsed command)
┌─────────────┐
│   Server    │ ◀── Command dispatch
└─────────────┘
       │
       ▼
┌─────────────┐
│   Command   │ ◀── Execute handler
│   Handler   │
└─────────────┘
       │
       ▼
┌─────────────┐
│     DB      │ ◀── Read/write data
└─────────────┘
       │
       ▼ (response)
┌─────────────┐
│   Client    │ ◀── Write buffer
└─────────────┘
       │
       ▼ (writable event)
┌─────────────┐
│  EventLoop  │ ◀── Send response
└─────────────┘
```

## Thread Model

Currently, the server uses a single-threaded event loop model (similar to Redis's historical design). All operations are processed sequentially on the main thread.

## Memory Model

- All data is stored in memory (no persistence)
- Each key has an optional expiration time
- Expired keys are cleaned up:
  - Lazily on access
  - Periodically via active expire cycle (every 100ms)
