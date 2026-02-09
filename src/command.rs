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
    ctx.db.data.insert(key, Value::String(value));
    RESPValue::SimpleString("OK".to_string())
}

fn handle_get(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'GET' must be bulk string".to_string()),
    };
    match ctx.db.data.get(&key) {
        Some(Value::String(val)) => RESPValue::BulkString(val.as_bytes().to_vec()),
        None => RESPValue::Null,
    }
}

fn handle_delete(ctx: &mut CommandCtx) -> RESPValue {
    let mut deleted = 0;
    for arg in &ctx.args {
        let key = match arg {
            RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
            _ => return RESPValue::Error("ERR wrong number of arguments for 'DEL' command".to_string()),
        };
        if ctx.db.data.remove(&key).is_some() {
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

        if ctx.db.data.contains_key(&key) {
            exists_count += 1;
        }
    }

    RESPValue::Integer(exists_count)
}
