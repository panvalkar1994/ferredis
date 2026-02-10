# Supported Commands

This document describes all Redis commands implemented in Redis-Rust.

## Command Flags

Commands can have the following flags:

| Flag | Description |
|------|-------------|
| `NEEDS_DB` | Command requires database access |
| `NEEDS_AUTH` | Command requires authentication (if password is set) |
| `ADMIN` | Administrative command (reserved for future use) |

## Connection Commands

### PING

Test server connectivity.

```
PING [message]
```

**Arity**: -1 (variable arguments)  
**Flags**: none

**Returns**:
- `PONG` if no argument
- The message if provided

**Example**:
```
> PING
PONG

> PING "Hello"
"Hello"
```

### AUTH

Authenticate with the server.

```
AUTH password
```

**Arity**: 2  
**Flags**: none

**Returns**:
- `OK` on successful authentication
- Error if password is incorrect or already authenticated

**Example**:
```
> AUTH mysecretpassword
OK
```

---

## Server Commands

### TIME

Get the server's current Unix timestamp.

```
TIME
```

**Arity**: 1  
**Flags**: none

**Returns**: Array with two elements:
1. Unix timestamp in seconds
2. Microseconds

**Example**:
```
> TIME
1) "1707580800"
2) "123456"
```

---

## String Commands

### SET

Set a key to a string value with optional expiration.

```
SET key value [EX seconds | PX milliseconds | EXAT unix-time | PXAT unix-time-ms] [NX | XX]
```

**Arity**: -3 (minimum 3 arguments)  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Options**:
- `EX seconds` - Set expiration in seconds
- `PX milliseconds` - Set expiration in milliseconds
- `EXAT unix-time` - Set expiration as Unix timestamp (seconds)
- `PXAT unix-time-ms` - Set expiration as Unix timestamp (milliseconds)
- `NX` - Only set if key does not exist
- `XX` - Only set if key already exists

**Returns**:
- `OK` on success
- `nil` if NX/XX condition not met
- Error on syntax error

**Examples**:
```
> SET mykey "Hello"
OK

> SET mykey "World" EX 10
OK

> SET mykey "value" NX
(nil)    # Key already exists

> SET newkey "value" XX
(nil)    # Key does not exist
```

### GET

Get the value of a key.

```
GET key
```

**Arity**: 2  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- The value of the key
- `nil` if key does not exist

**Example**:
```
> SET greeting "Hello"
OK

> GET greeting
"Hello"

> GET nonexistent
(nil)
```

---

## Numeric Commands

### INCR

Increment the integer value of a key by 1.

```
INCR key
```

**Arity**: 2  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- The new value after increment
- Error if value is not an integer

**Example**:
```
> SET counter 10
OK

> INCR counter
(integer) 11

> INCR newcounter    # Creates key with value 1
(integer) 1
```

### DECR

Decrement the integer value of a key by 1.

```
DECR key
```

**Arity**: 2  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- The new value after decrement
- Error if value is not an integer

**Example**:
```
> SET counter 10
OK

> DECR counter
(integer) 9

> DECR newcounter    # Creates key with value -1
(integer) -1
```

### INCRBY

Increment the integer value of a key by a specified amount.

```
INCRBY key increment
```

**Arity**: 3  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- The new value after increment
- Error if value is not an integer

**Example**:
```
> SET counter 10
OK

> INCRBY counter 5
(integer) 15
```

### DECRBY

Decrement the integer value of a key by a specified amount.

```
DECRBY key decrement
```

**Arity**: 3  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- The new value after decrement
- Error if value is not an integer

**Example**:
```
> SET counter 10
OK

> DECRBY counter 3
(integer) 7
```

---

## Key Commands

### DEL

Delete one or more keys.

```
DEL key [key ...]
```

**Arity**: -2 (minimum 2 arguments)  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**: The number of keys deleted

**Example**:
```
> SET key1 "Hello"
OK
> SET key2 "World"
OK

> DEL key1 key2 key3
(integer) 2
```

### EXISTS

Check if one or more keys exist.

```
EXISTS key [key ...]
```

**Arity**: -2 (minimum 2 arguments)  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**: The number of keys that exist

**Example**:
```
> SET key1 "Hello"
OK

> EXISTS key1 key2 key1
(integer) 2    # key1 counted twice
```

### TTL

Get the remaining time to live of a key in seconds.

```
TTL key
```

**Arity**: 2  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- TTL in seconds
- `-1` if key exists but has no expiration
- `-2` if key does not exist

**Example**:
```
> SET mykey "Hello" EX 10
OK

> TTL mykey
(integer) 8

> TTL nonexistent
(integer) -2
```

### PTTL

Get the remaining time to live of a key in milliseconds.

```
PTTL key
```

**Arity**: 2  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- TTL in milliseconds
- `-1` if key exists but has no expiration
- `-2` if key does not exist

**Example**:
```
> SET mykey "Hello" PX 10000
OK

> PTTL mykey
(integer) 8500
```

### EXPIRE

Set a key's time to live in seconds.

```
EXPIRE key seconds
```

**Arity**: 3  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- `1` if timeout was set
- `0` if key does not exist

**Example**:
```
> SET mykey "Hello"
OK

> EXPIRE mykey 10
(integer) 1

> TTL mykey
(integer) 10
```

### PEXPIRE

Set a key's time to live in milliseconds.

```
PEXPIRE key milliseconds
```

**Arity**: 3  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- `1` if timeout was set
- `0` if key does not exist

**Example**:
```
> SET mykey "Hello"
OK

> PEXPIRE mykey 10000
(integer) 1

> PTTL mykey
(integer) 9800
```

### PERSIST

Remove the expiration from a key.

```
PERSIST key
```

**Arity**: 2  
**Flags**: `NEEDS_DB`, `NEEDS_AUTH`

**Returns**:
- `1` if timeout was removed
- `0` if key does not exist or has no timeout

**Example**:
```
> SET mykey "Hello" EX 10
OK

> PERSIST mykey
(integer) 1

> TTL mykey
(integer) -1
```

---

## Command Reference Summary

| Command | Arity | Flags | Description |
|---------|-------|-------|-------------|
| PING | -1 | - | Test connectivity |
| AUTH | 2 | - | Authenticate |
| TIME | 1 | - | Get server time |
| SET | -3 | DB, AUTH | Set string value |
| GET | 2 | DB, AUTH | Get string value |
| DEL | -2 | DB, AUTH | Delete keys |
| EXISTS | -2 | DB, AUTH | Check key existence |
| INCR | 2 | DB, AUTH | Increment by 1 |
| DECR | 2 | DB, AUTH | Decrement by 1 |
| INCRBY | 3 | DB, AUTH | Increment by amount |
| DECRBY | 3 | DB, AUTH | Decrement by amount |
| TTL | 2 | DB, AUTH | Get TTL (seconds) |
| PTTL | 2 | DB, AUTH | Get TTL (milliseconds) |
| EXPIRE | 3 | DB, AUTH | Set TTL (seconds) |
| PEXPIRE | 3 | DB, AUTH | Set TTL (milliseconds) |
| PERSIST | 2 | DB, AUTH | Remove TTL |
