use crate::resp::RESPValue;

pub fn handle_command(value: RESPValue) -> RESPValue {
    match value {
        RESPValue::Array(mut items) => {
            if items.is_empty() {
                return RESPValue::Error("ERR empty command".to_string());
            }
            let command = match items.remove(0) {
                RESPValue::BulkString(bytes) => {
                    String::from_utf8_lossy(&bytes).to_ascii_uppercase()
                }
                _ => return RESPValue::Error("ERR expected bulk string command".to_string()),
            };
            match command.as_str() {
                "PING" => handle_ping(items),
                _ => RESPValue::Error(format!("ERR unknown command '{}'", command)),
            }
        }
        _ => RESPValue::Error("ERR expected array of command".to_string()),
    }
}

fn handle_ping(items: Vec<RESPValue>) -> RESPValue {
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
