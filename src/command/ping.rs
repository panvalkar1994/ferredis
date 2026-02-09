use crate::resp::RESPValue;

use super::CommandCtx;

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
