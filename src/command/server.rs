use crate::resp::RESPValue;

use super::CommandCtx;

pub fn handle_time(_ctx: &mut CommandCtx) -> RESPValue {
    let now = std::time::SystemTime::now();
    let since_epoch = now
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards");

    let seconds = since_epoch.as_secs();
    let microseconds = since_epoch.subsec_micros();

    RESPValue::Array(vec![
        RESPValue::BulkString(seconds.to_string().into_bytes()),
        RESPValue::BulkString(microseconds.to_string().into_bytes()),
    ])
}
