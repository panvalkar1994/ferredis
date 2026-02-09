use std::collections::HashMap;

use crate::{client::Client, config::Config, resp::RESPValue};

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
