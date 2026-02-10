use std::time::{SystemTime, UNIX_EPOCH};

use crate::{db::Value, resp::RESPValue};

use super::CommandCtx;

fn extract_bulk_string(val: &RESPValue) -> Option<String> {
    match val {
        RESPValue::BulkString(bytes) => Some(String::from_utf8_lossy(bytes).to_string()),
        _ => None,
    }
}

fn parse_int_arg(args: &[RESPValue], index: usize) -> Result<u64, RESPValue> {
    match args.get(index) {
        Some(RESPValue::BulkString(bytes)) => {
            String::from_utf8_lossy(bytes).parse::<u64>().map_err(|_| {
                RESPValue::Error("ERR value is not an integer or out of range".to_string())
            })
        }
        Some(_) => Err(RESPValue::Error("ERR syntax error".to_string())),
        None => Err(RESPValue::Error("ERR syntax error".to_string())),
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

#[derive(Default)]
struct SetOptions {
    expires_at: Option<u64>,
    nx: bool,
    xx: bool,
}

impl SetOptions {
    fn parse(args: &[RESPValue]) -> Result<Self, RESPValue> {
        let mut opts = SetOptions::default();
        let mut i = 2;

        while i < args.len() {
            let option = extract_bulk_string(&args[i])
                .ok_or_else(|| RESPValue::Error("ERR syntax error".to_string()))?
                .to_uppercase();

            match option.as_str() {
                "EX" => {
                    if opts.expires_at.is_some() {
                        return Err(RESPValue::Error("ERR syntax error".to_string()));
                    }
                    i += 1;
                    let seconds = parse_int_arg(args, i)?;
                    opts.expires_at = Some(now_secs() + seconds);
                }
                "PX" => {
                    if opts.expires_at.is_some() {
                        return Err(RESPValue::Error("ERR syntax error".to_string()));
                    }
                    i += 1;
                    let millis = parse_int_arg(args, i)?;
                    opts.expires_at = Some(now_millis() + millis);
                }
                "NX" => {
                    if opts.xx {
                        return Err(RESPValue::Error("ERR syntax error".to_string()));
                    }
                    opts.nx = true;
                }
                "XX" => {
                    if opts.nx {
                        return Err(RESPValue::Error("ERR syntax error".to_string()));
                    }
                    opts.xx = true;
                }
                _ => return Err(RESPValue::Error("ERR syntax error".to_string())),
            }
            i += 1;
        }

        Ok(opts)
    }
}

pub fn handle_set(ctx: &mut CommandCtx) -> RESPValue {
    let key = match extract_bulk_string(&ctx.args[0]) {
        Some(k) => k,
        None => return RESPValue::Error("ERR argument for 'SET' must be bulk string".to_string()),
    };
    let value = match extract_bulk_string(&ctx.args[1]) {
        Some(v) => v,
        None => return RESPValue::Error("ERR argument for 'SET' must be bulk string".to_string()),
    };

    let opts = match SetOptions::parse(&ctx.args) {
        Ok(o) => o,
        Err(e) => return e,
    };

    let exists = ctx.db.contains_key(&key);

    if opts.nx && exists {
        return RESPValue::Null;
    }
    if opts.xx && !exists {
        return RESPValue::Null;
    }

    ctx.db.insert(key.clone(), Value::String(value));

    if let Some(at) = opts.expires_at {
        ctx.db.set_ttl(&key, at);
    } else {
        ctx.db.persist(&key);
    }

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
