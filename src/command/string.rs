use crate::{db::Value, resp::RESPValue};

use super::CommandCtx;

pub fn handle_set(ctx: &mut CommandCtx) -> RESPValue {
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

pub fn handle_get(ctx: &mut CommandCtx) -> RESPValue {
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
