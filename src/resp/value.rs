#[derive(Debug)]
pub enum RESPValue {
    SimpleString(String),
    BulkString(Vec<u8>),
    Array(Vec<RESPValue>),
    Integer(i64),
    Error(String),
    Null,
}

pub enum ParseResult {
    Complete(RESPValue),
    Incomplete,
    Error(String),
}

pub(crate) enum ParseError {
    Incomplete,
    Invalid(String),
}
