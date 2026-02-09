use crate::{db::Value, resp::RESPValue};

use super::CommandCtx;

pub fn handle_incr(ctx: &mut CommandCtx) -> RESPValue {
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
        }
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => i + 1,
            Err(_) => {
                return RESPValue::Error(
                    "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
                );
            }
        },
        Some(_) => {
            return RESPValue::Error(
                "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
            );
        }
        None => 1, // If key doesn't exist, treat it as 0 and increment to 1
    };

    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}

pub fn handle_decr(ctx: &mut CommandCtx) -> RESPValue {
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
        }
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => i - 1,
            Err(_) => {
                return RESPValue::Error(
                    "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
                );
            }
        },
        Some(_) => {
            return RESPValue::Error(
                "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
            );
        }
        None => -1, // If key doesn't exist, treat it as 0 and decrement to -1
    };
    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}

pub fn handle_incrby(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => {
            return RESPValue::Error(
                "ERR argument for 'INCRBY' key must be bulk string".to_string(),
            );
        }
    };

    let increment = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let increment_str = String::from_utf8_lossy(bytes);
            match increment_str.parse::<i64>() {
                Ok(i) => i,
                Err(_) => {
                    return RESPValue::Error(
                        "ERR value is not an integer or out of range".to_string(),
                    );
                }
            }
        }
        _ => {
            return RESPValue::Error(
                "ERR argument for 'INCRBY' increment must be bulk string".to_string(),
            );
        }
    };

    let current_value = ctx.db.get(&key);
    let new_value = match current_value {
        Some(Value::Integer(i)) => match i.checked_add(increment) {
            Some(result) => result,
            None => return RESPValue::Error("ERR increment would overflow".to_string()),
        },
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => match i.checked_add(increment) {
                Some(result) => result,
                None => return RESPValue::Error("ERR increment would overflow".to_string()),
            },
            Err(_) => {
                return RESPValue::Error(
                    "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
                );
            }
        },
        Some(_) => {
            return RESPValue::Error(
                "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
            );
        }
        None => increment, // If key doesn't exist, treat it as 0 and add increment
    };

    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}

pub fn handle_decrby(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => {
            return RESPValue::Error(
                "ERR argument for 'DECRBY' key must be bulk string".to_string(),
            );
        }
    };

    let decrement = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let decrement_str = String::from_utf8_lossy(bytes);
            match decrement_str.parse::<i64>() {
                Ok(i) => i,
                Err(_) => {
                    return RESPValue::Error(
                        "ERR value is not an integer or out of range".to_string(),
                    );
                }
            }
        }
        _ => {
            return RESPValue::Error(
                "ERR argument for 'DECRBY' decrement must be bulk string".to_string(),
            );
        }
    };

    let current_value = ctx.db.get(&key);
    let new_value = match current_value {
        Some(Value::Integer(i)) => match i.checked_sub(decrement) {
            Some(result) => result,
            None => return RESPValue::Error("ERR decrement would underflow".to_string()),
        },
        Some(Value::String(s)) => match s.parse::<i64>() {
            Ok(i) => match i.checked_sub(decrement) {
                Some(result) => result,
                None => return RESPValue::Error("ERR decrement would underflow".to_string()),
            },
            Err(_) => {
                return RESPValue::Error(
                    "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
                );
            }
        },
        Some(_) => {
            return RESPValue::Error(
                "WRONGTYPE Operation against a key holding the wrong kind of value".to_string(),
            );
        }
        None => -decrement, // If key doesn't exist, treat it as 0 and subtract decrement
    };

    ctx.db.insert(key, Value::Integer(new_value));
    RESPValue::Integer(new_value)
}
