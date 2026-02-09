use crate::resp::RESPValue;

pub fn handle_ping(items: Vec<RESPValue>) -> RESPValue {
    if items.is_empty() {
        return RESPValue::SimpleString("PONG".to_string());
    }
    match items.len() {
        0 => RESPValue::SimpleString("PONG".to_string()),
        1 => match &items[0] {
            RESPValue::BulkString(bytes) => RESPValue::BulkString(bytes.clone()),
            _ => RESPValue::Error(
                "ERR argument for 'PING' must be bulk string or simple string".to_string(),
            ),
        },
        _ => RESPValue::Error("ERR wrong number of arguments for 'PING' command".to_string()),
    }
}
