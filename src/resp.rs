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

enum ParseError {
    Incomplete,
    Invalid(String),
}

pub trait Serialize {
    fn serialize(&self) -> Vec<u8>;
}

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

impl Serialize for RESPValue {
    fn serialize(&self) -> Vec<u8> {
        println!("Serializing RESPValue: {:?}", self);
        match self {
            RESPValue::SimpleString(s) => {
                let mut result = Vec::with_capacity(1 + s.len() + 2);
                result.push(b'+');
                result.extend_from_slice(s.as_bytes());
                result.extend_from_slice(b"\r\n");
                result
            }
            RESPValue::BulkString(bytes) => {
                let mut result =
                    Vec::with_capacity(1 + bytes.len().to_string().len() + 2 + bytes.len() + 2);
                result.push(b'$');
                result.extend_from_slice(bytes.len().to_string().as_bytes());
                result.extend_from_slice(b"\r\n");
                result.extend_from_slice(bytes);
                result.extend_from_slice(b"\r\n");
                result
            }
            RESPValue::Array(arr) => {
                let mut result = Vec::new();
                result.push(b'*');
                result.extend_from_slice(arr.len().to_string().as_bytes());
                result.extend_from_slice(b"\r\n");
                for item in arr {
                    result.extend_from_slice(&item.serialize());
                }
                result
            }
            RESPValue::Integer(n) => {
                let mut result = Vec::with_capacity(1 + n.to_string().len() + 2);
                result.push(b':');
                result.extend_from_slice(n.to_string().as_bytes());
                result.extend_from_slice(b"\r\n");
                result
            }
            RESPValue::Error(s) => {
                let mut result = Vec::with_capacity(1 + s.len() + 2);
                result.push(b'-');
                result.extend_from_slice(s.as_bytes());
                result.extend_from_slice(b"\r\n");
                result
            }
            RESPValue::Null => b"$-1\r\n".to_vec(),
        }
    }
}

pub struct Parser {
    pos: usize,
}

impl Parser {
    pub fn new() -> Self {
        Parser {
            pos: 0,
        }
    }

    pub fn peek(&self, buf: &Vec<u8>) -> Option<u8> {
        if self.pos < buf.len() {
            Some(buf[self.pos])
        } else {
            None
        }
    }

    pub fn next(&mut self, buf: &Vec<u8>) -> Option<u8> {
        if self.pos < buf.len() {
            let byte = buf[self.pos];
            self.pos += 1;
            Some(byte)
        } else {
            None
        }
    }

    pub fn parse(&mut self, buf: &mut Vec<u8>) -> ParseResult {
        if buf.is_empty() {
            return ParseResult::Incomplete;
        }
        
        let start = self.pos;
        match self.parse_value(buf) {
            Ok(value) => {
                // Remove the parsed data from the buffer
                buf.drain(0..self.pos);
                self.pos = 0; // Reset position for next parse
                ParseResult::Complete(value)
            }
            Err(ParseError::Incomplete) => {
                self.pos = start; // Reset position to start of value
                ParseResult::Incomplete
            }
            Err(ParseError::Invalid(err)) => {
                self.pos = start; // Reset position to start of value
                ParseResult::Error(err)
            }
        }
    }

    fn parse_value(&mut self, buf: &mut Vec<u8>) -> Result<RESPValue, ParseError> {
        let prev_pos = self.pos;
        println!("Parsing value at pos {}: {}", self.pos, String::from_utf8_lossy(&buf[self.pos..]));
        let result = match self.peek(buf) {
            Some(b'+') => {
                self.next(buf); // consume '+'
                self.parse_simple_string(buf)
            }
            Some(b'$') => {
                self.next(buf); // consume '$'
                self.parse_bulk_string(buf)
            }
            Some(b'*') => {
                self.next(buf); // consume '*'
                self.parse_array(buf)
            }
            Some(b':') => {
                self.next(buf); // consume ':'
                self.parse_length(buf).map(|n| RESPValue::Integer(n as i64))
            }
            Some(b'-') => {
                self.next(buf); // consume '-'
                self.parse_error(buf)
            }
            _ => Err(ParseError::Incomplete),
        };

        if result.is_ok() {
            result
        } else {
            // If parsing failed, we might have incomplete data, so we reset position
            self.pos = prev_pos;
            Err(ParseError::Incomplete)
        }
    }

    fn parse_error(&mut self, buf: &mut Vec<u8>) -> Result<RESPValue, ParseError> {
        let mut result = Vec::new();
        while let Some(byte) = self.next(buf) {
            if byte == b'\r' {
                if self.peek(buf) == Some(b'\n') {
                    self.next(buf); // consume '\n'
                    return String::from_utf8(result).ok().map(RESPValue::Error).ok_or(ParseError::Incomplete);
                } else {
                    // Invalid error string, should end with \r\n
                    return Err(ParseError::Incomplete);
                }
            }
            result.push(byte);
        }
        Err(ParseError::Incomplete)
    }

    fn parse_simple_string(&mut self, buf: &mut Vec<u8>) -> Result<RESPValue, ParseError> {
        let mut result = Vec::new();
        while let Some(byte) = self.next(buf) {
            if byte == b'\r' {
                if self.peek(buf) == Some(b'\n') {
                    self.next(buf); // consume '\n'
                    return String::from_utf8(result).ok().map(RESPValue::SimpleString).ok_or(ParseError::Incomplete);
                } else {
                    // Invalid simple string, should end with \r\n
                    return Err(ParseError::Incomplete);
                }
            }
            result.push(byte);
        }
        Err(ParseError::Incomplete)
    }

    fn parse_length(&mut self, buf: &mut Vec<u8>) -> Result<i32, ParseError> {
        let mut length_str = Vec::new();
        while let Some(byte) = self.next(buf) {
            if byte == b'\r' {
                if self.peek(buf) == Some(b'\n') {
                    self.next(buf); // consume '\n'
                    return String::from_utf8(length_str).ok().and_then(|s| s.parse::<i32>().ok()).ok_or(ParseError::Incomplete);
                } else {
                    // Invalid length, should end with \r\n
                    return Err(ParseError::Incomplete);
                }
            }
            length_str.push(byte);
        }
        Err(ParseError::Incomplete)
    }

    fn parse_bulk_string(&mut self, buf: &mut Vec<u8>) -> Result<RESPValue, ParseError> {
        let length = self.parse_length(buf)?;
        if length < 0 {
            return Ok(RESPValue::Null);
        }
        let mut result = Vec::new();
        for _ in 0..length {
            if let Some(byte) = self.next(buf) {
                result.push(byte);
            } else {
                // Incomplete bulk string data
                return Err(ParseError::Incomplete);
            }
        }

        if self.peek(buf) != Some(b'\r') {
            return Err(ParseError::Incomplete);
        }
        self.next(buf); // consume '\r'
        if self.peek(buf) != Some(b'\n') {
            return Err(ParseError::Incomplete);
        }
        self.next(buf); // consume '\n'
        Ok(RESPValue::BulkString(result))
    }

    fn parse_array(&mut self, buf: &mut Vec<u8>) -> Result<RESPValue, ParseError> {
        let length = self.parse_length(buf)?;
        if length < 0 {
            return Ok(RESPValue::Null);
        }
        let mut result = Vec::new();
        for _ in 0..length {
            match self.parse_value(buf) {
                Ok(value) => result.push(value),
                Err(e) => return Err(e),
            }
        }
        Ok(RESPValue::Array(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_string() {
        let mut parser = Parser::new();
        let mut buf = b"+OK\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::SimpleString(s)) => assert_eq!(s, "OK"),
            _ => panic!("Expected Complete SimpleString"),
        }
    }

    #[test]
    fn test_parse_error() {
        let mut parser = Parser::new();
        let mut buf = b"-ERR unknown command\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Error(s)) => assert_eq!(s, "ERR unknown command"),
            _ => panic!("Expected Complete Error"),
        }
    }

    #[test]
    fn test_parse_integer() {
        let mut parser = Parser::new();
        let mut buf = b":1000\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Integer(n)) => assert_eq!(n, 1000),
            _ => panic!("Expected Complete Integer"),
        }
    }

    #[test]
    fn test_parse_bulk_string() {
        let mut parser = Parser::new();
        let mut buf = b"$5\r\nhello\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::BulkString(bytes)) => assert_eq!(bytes, b"hello"),
            _ => panic!("Expected Complete BulkString"),
        }
    }

    #[test]
    fn test_parse_null_bulk_string() {
        let mut parser = Parser::new();
        let mut buf = b"$-1\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Null) => {}
            _ => panic!("Expected Complete Null"),
        }
    }

    #[test]
    fn test_parse_empty_bulk_string() {
        let mut parser = Parser::new();
        let mut buf = b"$0\r\n\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::BulkString(bytes)) => assert_eq!(bytes.len(), 0),
            _ => panic!("Expected Complete empty BulkString"),
        }
    }

    #[test]
    fn test_parse_array() {
        let mut parser = Parser::new();
        let mut buf = b"*2\r\n$5\r\nhello\r\n$5\r\nworld\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Array(arr)) => {
                assert_eq!(arr.len(), 2);
                match &arr[0] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"hello"),
                    _ => panic!("Expected BulkString in array"),
                }
                match &arr[1] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"world"),
                    _ => panic!("Expected BulkString in array"),
                }
            }
            _ => panic!("Expected Complete Array"),
        }
    }

    #[test]
    fn test_parse_empty_array() {
        let mut parser = Parser::new();
        let mut buf = b"*0\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Array(arr)) => assert_eq!(arr.len(), 0),
            _ => panic!("Expected Complete empty Array"),
        }
    }

    #[test]
    fn test_parse_null_array() {
        let mut parser = Parser::new();
        let mut buf = b"*-1\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Null) => {}
            _ => panic!("Expected Complete Null"),
        }
    }

    #[test]
    fn test_parse_mixed_array() {
        let mut parser = Parser::new();
        let mut buf = b"*3\r\n:1\r\n+OK\r\n$5\r\nhello\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Array(arr)) => {
                assert_eq!(arr.len(), 3);
                match arr[0] {
                    RESPValue::Integer(n) => assert_eq!(n, 1),
                    _ => panic!("Expected Integer"),
                }
                match &arr[1] {
                    RESPValue::SimpleString(s) => assert_eq!(s, "OK"),
                    _ => panic!("Expected SimpleString"),
                }
                match &arr[2] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"hello"),
                    _ => panic!("Expected BulkString"),
                }
            }
            _ => panic!("Expected Complete Array"),
        }
    }

    #[test]
    fn test_parse_incomplete_data() {
        let mut parser = Parser::new();
        let mut buf = b"+OK".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Incomplete => {},
            _ => panic!("Expected Incomplete"),
        }
        // Add the rest of the data to the same buffer
        buf.extend_from_slice(b"\r\n");
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::SimpleString(s)) => assert_eq!(s, "OK"),
            _ => panic!("Expected Complete SimpleString"),
        }
    }

    #[test]
    fn test_parse_redis_command() {
        let mut parser = Parser::new();
        // Typical Redis command: *3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n
        let mut buf = b"*3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n".to_vec();
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Array(arr)) => {
                assert_eq!(arr.len(), 3);
                match &arr[0] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"SET"),
                    _ => panic!("Expected BulkString"),
                }
                match &arr[1] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"key"),
                    _ => panic!("Expected BulkString"),
                }
                match &arr[2] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"value"),
                    _ => panic!("Expected BulkString"),
                }
            }
            _ => panic!("Expected Complete Array"),
        }
    }

    #[test]
    fn test_parse_multiple_messages() {
        let mut parser = Parser::new();
        let mut buf = b"+OK\r\n+PONG\r\n".to_vec();
        let result1 = parser.parse(&mut buf);
        match result1 {
            ParseResult::Complete(RESPValue::SimpleString(s)) => assert_eq!(s, "OK"),
            _ => panic!("Expected Complete SimpleString"),
        }

        // Buffer should have remaining data after first parse
        let result2 = parser.parse(&mut buf);
        match result2 {
            ParseResult::Complete(RESPValue::SimpleString(s)) => assert_eq!(s, "PONG"),
            _ => panic!("Expected Complete SimpleString"),
        }
    }

    // Serialization tests
    #[test]
    fn test_serialize_simple_string() {
        let value = RESPValue::SimpleString("OK".to_string());
        let serialized = value.serialize();
        assert_eq!(serialized, b"+OK\r\n");
    }

    #[test]
    fn test_serialize_error() {
        let value = RESPValue::Error("ERR unknown command".to_string());
        let serialized = value.serialize();
        assert_eq!(serialized, b"-ERR unknown command\r\n");
    }

    #[test]
    fn test_serialize_integer() {
        let value = RESPValue::Integer(1000);
        let serialized = value.serialize();
        assert_eq!(serialized, b":1000\r\n");
    }

    #[test]
    fn test_serialize_bulk_string() {
        let value = RESPValue::BulkString(b"hello".to_vec());
        let serialized = value.serialize();
        assert_eq!(serialized, b"$5\r\nhello\r\n");
    }

    #[test]
    fn test_serialize_null() {
        let value = RESPValue::Null;
        let serialized = value.serialize();
        assert_eq!(serialized, b"$-1\r\n");
    }

    #[test]
    fn test_serialize_empty_bulk_string() {
        let value = RESPValue::BulkString(Vec::new());
        let serialized = value.serialize();
        assert_eq!(serialized, b"$0\r\n\r\n");
    }

    #[test]
    fn test_serialize_array() {
        let value = RESPValue::Array(vec![
            RESPValue::BulkString(b"hello".to_vec()),
            RESPValue::BulkString(b"world".to_vec()),
        ]);
        let serialized = value.serialize();
        assert_eq!(serialized, b"*2\r\n$5\r\nhello\r\n$5\r\nworld\r\n");
    }

    #[test]
    fn test_serialize_empty_array() {
        let value = RESPValue::Array(Vec::new());
        let serialized = value.serialize();
        assert_eq!(serialized, b"*0\r\n");
    }

    #[test]
    fn test_serialize_mixed_array() {
        let value = RESPValue::Array(vec![
            RESPValue::Integer(1),
            RESPValue::SimpleString("OK".to_string()),
            RESPValue::BulkString(b"hello".to_vec()),
        ]);
        let serialized = value.serialize();
        assert_eq!(serialized, b"*3\r\n:1\r\n+OK\r\n$5\r\nhello\r\n");
    }

    #[test]
    fn test_roundtrip_simple_string() {
        let original = RESPValue::SimpleString("PONG".to_string());
        let serialized = original.serialize();
        let mut parser = Parser::new();
        let mut buf = serialized;
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::SimpleString(s)) => assert_eq!(s, "PONG"),
            _ => panic!("Expected Complete SimpleString"),
        }
    }

    #[test]
    fn test_roundtrip_bulk_string() {
        let original = RESPValue::BulkString(b"test data".to_vec());
        let serialized = original.serialize();
        let mut parser = Parser::new();
        let mut buf = serialized;
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::BulkString(bytes)) => assert_eq!(bytes, b"test data"),
            _ => panic!("Expected Complete BulkString"),
        }
    }

    #[test]
    fn test_roundtrip_array() {
        let original = RESPValue::Array(vec![
            RESPValue::BulkString(b"SET".to_vec()),
            RESPValue::BulkString(b"key".to_vec()),
            RESPValue::BulkString(b"value".to_vec()),
        ]);
        let serialized = original.serialize();
        let mut parser = Parser::new();
        let mut buf = serialized;
        let result = parser.parse(&mut buf);
        match result {
            ParseResult::Complete(RESPValue::Array(arr)) => {
                assert_eq!(arr.len(), 3);
                match &arr[0] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"SET"),
                    _ => panic!("Expected BulkString"),
                }
            }
            _ => panic!("Expected Complete Array"),
        }
    }
}
