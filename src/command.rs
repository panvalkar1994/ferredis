use std::collections::HashMap;

use crate::{client::Client, config::Config, db::{DB, Value}, resp::RESPValue};

bitflags::bitflags! {
    pub struct CommandFlags: u32 {
        const NEEDS_DB   = 0b0001;
        const NEEDS_AUTH = 0b0010;
        const ADMIN      = 0b0100;
    }
}

pub struct CommandCtx<'c> {
    pub config: &'c Config,
    pub client: &'c mut Client,
    pub args: Vec<RESPValue>,
    pub db: &'c mut DB,
}

pub type CommandFn = fn(&mut CommandCtx) -> RESPValue;

pub struct Command {
    pub name: &'static str,
    pub arity: i32,
    pub flags: CommandFlags,
    pub handler: CommandFn,
}

pub fn build_command_table() -> HashMap<&'static str, Command> {
    let mut commands = HashMap::new();
    commands.insert(
        "PING",
        Command {
            name: "PING",
            arity: -1,
            flags: CommandFlags::empty(),
            handler: |ctx| crate::command::handle_ping(ctx),
        },
    );
    commands.insert(
        "AUTH",
        Command {
            name: "AUTH",
            arity: 2,
            flags: CommandFlags::empty(),
            handler: |ctx| crate::command::handle_auth(ctx),
        },
    );
    commands.insert(
        "SET",
        Command {
            name: "SET",
            arity: -3,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_set,
        },
    );

    commands.insert(
        "GET",
        Command {
            name: "GET",
            arity: 2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_get,
        },
    );

    commands.insert(
        "DEL",
        Command {
            name: "DEL",
            arity: -2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_delete,
        },
    );

    commands.insert(
        "EXISTS",
        Command {
            name: "EXISTS",
            arity: -2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_exists,
        },
    );

    commands.insert(
        "INCR",
        Command {
            name: "INCR",
            arity: 2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_incr,
        },
    );

    commands.insert(
        "DECR",
        Command {
            name: "DECR",
            arity: 2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_decr,
        },
    );

    commands.insert(
        "INCRBY",
        Command {
            name: "INCRBY",
            arity: 3,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_incrby,
        },
    );

    commands.insert(
        "DECRBY",
        Command {
            name: "DECRBY",
            arity: 3,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_decrby,
        },
    );

    commands.insert(
        "TIME",
        Command {
            name: "TIME",
            arity: 1,
            flags: CommandFlags::empty(),
            handler: handle_time,
        },
    );

    commands.insert(
        "TTL",
        Command {
            name: "TTL",
            arity: 2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_ttl,
        },
    );

    commands.insert(
        "EXPIRE",
        Command {
            name: "EXPIRE",
            arity: 3,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_expire,
        },
    );

    commands.insert(
        "PERSIST",
        Command {
            name: "PERSIST",
            arity: 2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_persist,
        },
    );

    commands.insert(
        "PTTL",
        Command {
            name: "PTTL",
            arity: 2,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_pttl,
        },
    );

    commands.insert(
        "PEXPIRE",
        Command {
            name: "PEXPIRE",
            arity: 3,
            flags: CommandFlags::NEEDS_DB | CommandFlags::NEEDS_AUTH,
            handler: handle_pexpire,
        },
    );

    // Add more commands here
    commands
}

pub fn handle_ping(ctx: &mut CommandCtx) -> RESPValue {
    if ctx.args.is_empty() {
        return RESPValue::SimpleString("PONG".to_string());
    }
    match ctx.args.len() {
        0 => RESPValue::SimpleString("PONG".to_string()),
        1 => match &ctx.args[0] {
            RESPValue::BulkString(bytes) => RESPValue::BulkString(bytes.clone()),
            _ => RESPValue::Error(
                "ERR argument for 'PING' must be bulk string or simple string".to_string(),
            ),
        },
        _ => RESPValue::Error("ERR wrong number of arguments for 'PING' command".to_string()),
    }
}

fn handle_auth(ctx: &mut CommandCtx) -> RESPValue {
    if ctx.args.len() != 1 {
        return RESPValue::Error("ERR wrong number of arguments for 'AUTH' command".to_string());
    }
    match &ctx.args[0] {
        RESPValue::BulkString(bytes) => {
            let password = String::from_utf8_lossy(bytes);
            if let Some(ref required_pass) = ctx.config.requirepass {
                if password == *required_pass {
                    if ctx.client.authenticated {
                        return RESPValue::Error("ERR already authenticated".to_string());
                    }

                    ctx.client.authenticated = true;
                    RESPValue::SimpleString("OK".to_string())
                } else {
                    RESPValue::Error("ERR invalid password".to_string())
                }
            } else {
                RESPValue::Error("ERR no password is set".to_string())
            }
        }
        _ => RESPValue::Error(
            "ERR argument for 'AUTH' must be bulk string or simple string".to_string(),
        ),
    }
}

fn handle_set(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'SET' must be bulk string".to_string()),
    };
    let value = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'SET' must be bulk string".to_string()),
    };
    ctx.db.insert(key, Value::String(value));
    RESPValue::SimpleString("OK".to_string())
}

fn handle_get(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'GET' must be bulk string".to_string()),
    };
    match ctx.db.get(&key) {
        Some(Value::String(val)) => RESPValue::BulkString(val.as_bytes().to_vec()),
        Some(Value::Integer(i)) => RESPValue::BulkString(i.to_string().as_bytes().to_vec()),
        Some(_) => RESPValue::Error("ERR value is not a string".to_string()),
        None => RESPValue::Null,
    }
}

fn handle_delete(ctx: &mut CommandCtx) -> RESPValue {
    let mut deleted = 0;
    for arg in &ctx.args {
        let key = match arg {
            RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
            _ => return RESPValue::Error("ERR argument for 'DEL' must be bulk string".to_string()),
        };
        if ctx.db.remove(&key).is_some() {
            deleted += 1;
        }
    }
    RESPValue::Integer(deleted)
}

fn handle_exists(ctx: &mut CommandCtx) -> RESPValue {
    let mut exists_count = 0;

    for arg in &ctx.args {
        let key = match arg {
            RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
            _ => {
                return RESPValue::Error(
                    "ERR argument for 'EXISTS' must be bulk string".to_string()
                )
            }
        };

        if ctx.db.contains_key(&key) {
            exists_count += 1;
        }
    }

    RESPValue::Integer(exists_count)
}

fn handle_incr(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'INCR' must be bulk string".to_string()),
    };

    let current_value = ctx.db.get(&key);
    let new_value = match current_value {
        Some(Value::Integer(i)) => {
            if i == i64::MAX {
                return RESPValue::Error("ERR increment would overflow".to_string());
            }
            i + 1
        },
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => i + 1,
            Err(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        },
        Some(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        None => 1, // If key doesn't exist, treat it as 0 and increment to 1
    };

    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}

fn handle_decr(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'DECR' must be bulk string".to_string()),
    };

    let current_value = ctx.db.get(&key);
    let new_value = match current_value {
        Some(Value::Integer(i)) => {
            if i == i64::MIN {
                return RESPValue::Error("ERR decrement would underflow".to_string());
            }
            i - 1
        },
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => i - 1,
            Err(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        },
        Some(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        None =>-1, // If key doesn't exist, treat it as 0 and decrement to -1
    };
    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}

fn handle_incrby(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'INCRBY' key must be bulk string".to_string()),
    };

    let increment = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let increment_str = String::from_utf8_lossy(bytes);
            match increment_str.parse::<i64>() {
                Ok(i) => i,
                Err(_) => return RESPValue::Error("ERR value is not an integer or out of range".to_string()),
            }
        },
        _ => return RESPValue::Error("ERR argument for 'INCRBY' increment must be bulk string".to_string()),
    };

    let current_value = ctx.db.get(&key);
    let new_value = match current_value {
        Some(Value::Integer(i)) => {
            match i.checked_add(increment) {
                Some(result) => result,
                None => return RESPValue::Error("ERR increment would overflow".to_string()),
            }
        },
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => match i.checked_add(increment) {
                Some(result) => result,
                None => return RESPValue::Error("ERR increment would overflow".to_string()),
            },
            Err(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        },
        Some(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        None => increment, // If key doesn't exist, treat it as 0 and add increment
    };

    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}

fn handle_decrby(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'DECRBY' key must be bulk string".to_string()),
    };

    let decrement = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let decrement_str = String::from_utf8_lossy(bytes);
            match decrement_str.parse::<i64>() {
                Ok(i) => i,
                Err(_) => return RESPValue::Error("ERR value is not an integer or out of range".to_string()),
            }
        },
        _ => return RESPValue::Error("ERR argument for 'DECRBY' decrement must be bulk string".to_string()),
    };

    let current_value = ctx.db.get(&key);
    let new_value = match current_value {
        Some(Value::Integer(i)) => {
            match i.checked_sub(decrement) {
                Some(result) => result,
                None => return RESPValue::Error("ERR decrement would underflow".to_string()),
            }
        },
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => match i.checked_sub(decrement) {
                Some(result) => result,
                None => return RESPValue::Error("ERR decrement would underflow".to_string()),
            },
            Err(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        },
        Some(_) => return RESPValue::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()),
        None => -decrement, // If key doesn't exist, treat it as 0 and subtract decrement
    };

    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}

fn handle_time(_ctx: &mut CommandCtx) -> RESPValue {
    let now = std::time::SystemTime::now();
    let since_epoch = now.duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards");
    
    let seconds = since_epoch.as_secs();
    let microseconds = since_epoch.subsec_micros();
    
    RESPValue::Array(vec![
        RESPValue::BulkString(seconds.to_string().into_bytes()),
        RESPValue::BulkString(microseconds.to_string().into_bytes()),
    ])
}

fn handle_ttl(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'TTL' must be bulk string".to_string()),
    };
    
    let ttl = ctx.db.ttl(&key);
    RESPValue::Integer(ttl)
}

fn handle_expire(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'EXPIRE' key must be bulk string".to_string()),
    };
    
    let seconds = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let seconds_str = String::from_utf8_lossy(bytes);
            match seconds_str.parse::<u64>() {
                Ok(s) => s,
                Err(_) => return RESPValue::Error("ERR value is not an integer or out of range".to_string()),
            }
        },
        _ => return RESPValue::Error("ERR argument for 'EXPIRE' seconds must be bulk string".to_string()),
    };
    
    let success = ctx.db.expire(&key, seconds);
    RESPValue::Integer(if success { 1 } else { 0 })
}

fn handle_persist(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'PERSIST' must be bulk string".to_string()),
    };
    
    let success = ctx.db.persist(&key);
    RESPValue::Integer(if success { 1 } else { 0 })
}

fn handle_pttl(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'PTTL' must be bulk string".to_string()),
    };
    
    let ttl_millis = ctx.db.pttl(&key);
    RESPValue::Integer(ttl_millis)
}

fn handle_pexpire(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'PEXPIRE' key must be bulk string".to_string()),
    };
    
    let milliseconds = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let millis_str = String::from_utf8_lossy(bytes);
            match millis_str.parse::<u64>() {
                Ok(m) => m,
                Err(_) => return RESPValue::Error("ERR value is not an integer or out of range".to_string()),
            }
        },
        _ => return RESPValue::Error("ERR argument for 'PEXPIRE' milliseconds must be bulk string".to_string()),
    };
    
    let success = ctx.db.pexpire(&key, milliseconds);
    RESPValue::Integer(if success { 1 } else { 0 })
}
