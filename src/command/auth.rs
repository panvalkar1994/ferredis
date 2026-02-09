use crate::resp::RESPValue;

use super::CommandCtx;

pub fn handle_auth(ctx: &mut CommandCtx) -> RESPValue {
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
