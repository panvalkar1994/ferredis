use crate::resp::RESPValue;

use super::CommandCtx;

pub fn handle_delete(ctx: &mut CommandCtx) -> RESPValue {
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

pub fn handle_exists(ctx: &mut CommandCtx) -> RESPValue {
    let mut exists_count = 0;

    for arg in &ctx.args {
        let key = match arg {
            RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
            _ => {
                return RESPValue::Error(
                    "ERR argument for 'EXISTS' must be bulk string".to_string(),
                );
            }
        };

        if ctx.db.contains_key(&key) {
            exists_count += 1;
        }
    }

    RESPValue::Integer(exists_count)
}

pub fn handle_ttl(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'TTL' must be bulk string".to_string()),
    };

    let ttl = ctx.db.ttl(&key);
    RESPValue::Integer(ttl)
}

pub fn handle_expire(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => {
            return RESPValue::Error(
                "ERR argument for 'EXPIRE' key must be bulk string".to_string(),
            );
        }
    };

    let seconds = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let seconds_str = String::from_utf8_lossy(bytes);
            match seconds_str.parse::<u64>() {
                Ok(s) => s,
                Err(_) => {
                    return RESPValue::Error(
                        "ERR value is not an integer or out of range".to_string(),
                    );
                }
            }
        }
        _ => {
            return RESPValue::Error(
                "ERR argument for 'EXPIRE' seconds must be bulk string".to_string(),
            );
        }
    };

    let success = ctx.db.expire(&key, seconds);
    RESPValue::Integer(if success { 1 } else { 0 })
}

pub fn handle_persist(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'PERSIST' must be bulk string".to_string()),
    };

    let success = ctx.db.persist(&key);
    RESPValue::Integer(if success { 1 } else { 0 })
}

pub fn handle_pttl(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => return RESPValue::Error("ERR argument for 'PTTL' must be bulk string".to_string()),
    };

    let ttl_millis = ctx.db.pttl(&key);
    RESPValue::Integer(ttl_millis)
}

pub fn handle_pexpire(ctx: &mut CommandCtx) -> RESPValue {
    let key = match &ctx.args[0] {
        RESPValue::BulkString(bytes) => String::from_utf8_lossy(bytes).to_string(),
        _ => {
            return RESPValue::Error(
                "ERR argument for 'PEXPIRE' key must be bulk string".to_string(),
            );
        }
    };

    let milliseconds = match &ctx.args[1] {
        RESPValue::BulkString(bytes) => {
            let millis_str = String::from_utf8_lossy(bytes);
            match millis_str.parse::<u64>() {
                Ok(m) => m,
                Err(_) => {
                    return RESPValue::Error(
                        "ERR value is not an integer or out of range".to_string(),
                    );
                }
            }
        }
        _ => {
            return RESPValue::Error(
                "ERR argument for 'PEXPIRE' milliseconds must be bulk string".to_string(),
            );
        }
    };

    let success = ctx.db.pexpire(&key, milliseconds);
    RESPValue::Integer(if success { 1 } else { 0 })
}
