# RESP Protocol Implementation

## Overview

RESP (REdis Serialization Protocol) is a simple protocol used for communication between Redis clients and the server. Redis-Rust implements RESP version 2.

## Data Types

### Simple Strings

Prefixed with `+`, terminated with `\r\n`.

```
+OK\r\n
```

Used for simple status replies like "OK" or "PONG".

### Errors

Prefixed with `-`, terminated with `\r\n`.

```
-ERR unknown command 'foo'\r\n
-WRONGTYPE Operation against a key holding the wrong kind of value\r\n
```

### Integers

Prefixed with `:`, terminated with `\r\n`.

```
:1000\r\n
:-50\r\n
:0\r\n
```

### Bulk Strings

Prefixed with `$`, followed by length, then the string data.

```
$5\r\nhello\r\n
```

Null bulk strings (nil):
```
$-1\r\n
```

Empty bulk strings:
```
$0\r\n\r\n
```

### Arrays

Prefixed with `*`, followed by number of elements, then each element.

```
*2\r\n$5\r\nhello\r\n$5\r\nworld\r\n
```

Null arrays:
```
*-1\r\n
```

Empty arrays:
```
*0\r\n
```

Nested arrays:
```
*2\r\n*2\r\n:1\r\n:2\r\n*2\r\n:3\r\n:4\r\n
```

## Implementation

### Value Types (`value.rs`)

```rust
#[derive(Debug)]
pub enum RESPValue {
    SimpleString(String),
    BulkString(Vec<u8>),
    Array(Vec<RESPValue>),
    Integer(i64),
    Error(String),
    Null,
}

pub enum ParseResult {
    Complete(RESPValue),
    Incomplete,
    Error(String),
}
```

### Parser (`parser.rs`)

The parser is designed for incremental parsing, handling partial data:

```rust
pub struct Parser {
    state: ParserState,
}

impl Parser {
    pub fn new() -> Self;
    pub fn parse(&mut self, buf: &mut Vec<u8>) -> ParseResult;
}
```

**Parsing flow**:
1. Read type prefix (`+`, `-`, `:`, `$`, `*`)
2. Parse length/content based on type
3. Handle incomplete data gracefully
4. Drain consumed bytes from buffer

### Serializer (`serialize.rs`)

```rust
pub trait Serialize {
    fn serialize(&self) -> Vec<u8>;
}

impl Serialize for RESPValue {
    fn serialize(&self) -> Vec<u8> {
        match self {
            RESPValue::SimpleString(s) => format!("+{}\r\n", s).into_bytes(),
            RESPValue::Error(s) => format!("-{}\r\n", s).into_bytes(),
            RESPValue::Integer(i) => format!(":{}\r\n", i).into_bytes(),
            RESPValue::BulkString(bytes) => {
                let mut result = format!("${}\r\n", bytes.len()).into_bytes();
                result.extend_from_slice(bytes);
                result.extend_from_slice(b"\r\n");
                result
            }
            RESPValue::Null => b"$-1\r\n".to_vec(),
            RESPValue::Array(items) => {
                let mut result = format!("*{}\r\n", items.len()).into_bytes();
                for item in items {
                    result.extend(item.serialize());
                }
                result
            }
        }
    }
}
```

## Protocol Examples

### PING Command

Request:
```
*1\r\n$4\r\nPING\r\n
```

Response:
```
+PONG\r\n
```

### SET Command

Request:
```
*3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n
```

Response:
```
+OK\r\n
```

### GET Command

Request:
```
*2\r\n$3\r\nGET\r\n$3\r\nkey\r\n
```

Response (key exists):
```
$5\r\nvalue\r\n
```

Response (key not found):
```
$-1\r\n
```

### INCR Command

Request:
```
*2\r\n$4\r\nINCR\r\n$7\r\ncounter\r\n
```

Response:
```
:1\r\n
```

### TIME Command

Request:
```
*1\r\n$4\r\nTIME\r\n
```

Response:
```
*2\r\n$10\r\n1707580800\r\n$6\r\n123456\r\n
```

### Error Response

Request (unknown command):
```
*1\r\n$7\r\nUNKNOWN\r\n
```

Response:
```
-ERR unknown command 'UNKNOWN'\r\n
```

## Inline Commands

Redis also supports inline commands (space-separated, without RESP framing):

```
PING
SET key value
GET key
```

**Note**: The current implementation only supports RESP-encoded commands, not inline commands.

## Testing

The parser includes comprehensive tests:

```rust
#[test]
fn test_parse_simple_string() {
    let mut parser = Parser::new();
    let mut buf = b"+OK\r\n".to_vec();
    let result = parser.parse(&mut buf);
    match result {
        ParseResult::Complete(RESPValue::SimpleString(s)) => assert_eq!(s, "OK"),
        _ => panic!("Expected Complete SimpleString"),
    }
}
```

Test coverage includes:
- Simple strings
- Error strings
- Integers (positive and negative)
- Bulk strings (including empty and null)
- Arrays (including nested and empty)
- Incomplete data handling
- Invalid data handling

## Binary Safety

RESP is binary-safe for bulk strings and arrays. The implementation uses `Vec<u8>` for bulk string content to preserve binary data:

```rust
RESPValue::BulkString(Vec<u8>)  // Binary-safe
```

This allows storing arbitrary binary data as values.

## Performance Considerations

1. **Zero-copy where possible**: Parser drains bytes from buffer
2. **Incremental parsing**: Handles partial data without blocking
3. **Pre-allocated buffers**: Clients use capacity hints for buffers
4. **Efficient serialization**: Direct byte manipulation, minimal allocations
