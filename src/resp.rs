pub enum RESPValue {
    SimpleString(String),
    BulkString(Vec<u8>),
    Array(Vec<RESPValue>),
    Integer(i64),
    Error(String),
    Null,
}

trait Serialize {
    fn serialize(&self) -> Vec<u8>;
}

impl Serialize for RESPValue {
    fn serialize(&self) -> Vec<u8> {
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

struct Parser {
    buffer: Vec<u8>,
    pos: usize,
}

impl Parser {
    pub fn new() -> Self {
        Parser {
            buffer: Vec::new(),
            pos: 0,
        }
    }

    pub fn peek(&self) -> Option<u8> {
        if self.pos < self.buffer.len() {
            Some(self.buffer[self.pos])
        } else {
            None
        }
    }

    pub fn next(&mut self) -> Option<u8> {
        if self.pos < self.buffer.len() {
            let byte = self.buffer[self.pos];
            self.pos += 1;
            Some(byte)
        } else {
            None
        }
    }

    pub fn parse(&mut self, data: &[u8]) -> Option<RESPValue> {
        self.buffer.extend_from_slice(data);
        let prev_pos = self.pos;
        let result = self.parse_value();
        if result.is_some() {
            // Remove parsed data from buffer
            self.buffer.drain(0..self.pos);
            self.pos = 0;
        } else {
            // If parsing failed, we might have incomplete data, so we keep it in the buffer
            self.pos = prev_pos;
        }
        result
    }

    fn parse_value(&mut self) -> Option<RESPValue> {
        let prev_pos = self.pos;
        let result = match self.peek()? {
            b'+' => {
                self.next(); // consume '+'
                self.parse_simple_string()
            }
            b'$' => {
                self.next(); // consume '$'
                self.parse_bulk_string()
            }
            b'*' => {
                self.next(); // consume '*'
                self.parse_array()
            }
            b':' => {
                self.next(); // consume ':'
                self.parse_length().map(|n| RESPValue::Integer(n as i64))
            }
            b'-' => {
                self.next(); // consume '-'
                self.parse_error()
            }
            _ => None,
        };

        if result.is_some() {
            result
        } else {
            // If parsing failed, we might have incomplete data, so we reset position
            self.pos = prev_pos;
            None
        }
    }

    fn parse_error(&mut self) -> Option<RESPValue> {
        let mut result = Vec::new();
        while let Some(byte) = self.next() {
            if byte == b'\r' {
                if self.peek() == Some(b'\n') {
                    self.next(); // consume '\n'
                    return String::from_utf8(result).ok().map(RESPValue::Error);
                } else {
                    // Invalid error string, should end with \r\n
                    return None;
                }
            }
            result.push(byte);
        }
        None
    }

    fn parse_simple_string(&mut self) -> Option<RESPValue> {
        let mut result = Vec::new();
        while let Some(byte) = self.next() {
            if byte == b'\r' {
                if self.peek() == Some(b'\n') {
                    self.next(); // consume '\n'
                    return String::from_utf8(result).ok().map(RESPValue::SimpleString);
                } else {
                    // Invalid simple string, should end with \r\n
                    return None;
                }
            }
            result.push(byte);
        }
        None
    }

    fn parse_length(&mut self) -> Option<i32> {
        let mut length_str = Vec::new();
        while let Some(byte) = self.next() {
            if byte == b'\r' {
                if self.peek() == Some(b'\n') {
                    self.next(); // consume '\n'
                    return String::from_utf8(length_str).ok()?.parse::<i32>().ok();
                } else {
                    // Invalid length, should end with \r\n
                    return None;
                }
            }
            length_str.push(byte);
        }
        None
    }

    fn parse_bulk_string(&mut self) -> Option<RESPValue> {
        let length = self.parse_length()?;
        if length < 0 {
            return Some(RESPValue::Null);
        }
        let mut result = Vec::new();
        for _ in 0..length {
            if let Some(byte) = self.next() {
                result.push(byte);
            } else {
                // Incomplete bulk string data
                return None;
            }
        }

        if self.peek() != Some(b'\r') {
            return None;
        }
        self.next(); // consume '\r'
        if self.peek() != Some(b'\n') {
            return None;
        }
        self.next(); // consume '\n'
        Some(RESPValue::BulkString(result))
    }

    fn parse_array(&mut self) -> Option<RESPValue> {
        let length = self.parse_length()?;
        if length < 0 {
            return Some(RESPValue::Null);
        }
        let mut result = Vec::new();
        for _ in 0..length {
            if let Some(value) = self.parse_value() {
                result.push(value);
            } else {
                return None;
            }
        }
        Some(RESPValue::Array(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_string() {
        let mut parser = Parser::new();
        let result = parser.parse(b"+OK\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::SimpleString(s) => assert_eq!(s, "OK"),
            _ => panic!("Expected SimpleString"),
        }
    }

    #[test]
    fn test_parse_error() {
        let mut parser = Parser::new();
        let result = parser.parse(b"-ERR unknown command\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Error(s) => assert_eq!(s, "ERR unknown command"),
            _ => panic!("Expected Error"),
        }
    }

    #[test]
    fn test_parse_integer() {
        let mut parser = Parser::new();
        let result = parser.parse(b":1000\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Integer(n) => assert_eq!(n, 1000),
            _ => panic!("Expected Integer"),
        }
    }

    #[test]
    fn test_parse_bulk_string() {
        let mut parser = Parser::new();
        let result = parser.parse(b"$5\r\nhello\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::BulkString(bytes) => assert_eq!(bytes, b"hello"),
            _ => panic!("Expected BulkString"),
        }
    }

    #[test]
    fn test_parse_null_bulk_string() {
        let mut parser = Parser::new();
        let result = parser.parse(b"$-1\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Null => {}
            _ => panic!("Expected Null"),
        }
    }

    #[test]
    fn test_parse_empty_bulk_string() {
        let mut parser = Parser::new();
        let result = parser.parse(b"$0\r\n\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::BulkString(bytes) => assert_eq!(bytes.len(), 0),
            _ => panic!("Expected empty BulkString"),
        }
    }

    #[test]
    fn test_parse_array() {
        let mut parser = Parser::new();
        let result = parser.parse(b"*2\r\n$5\r\nhello\r\n$5\r\nworld\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Array(arr) => {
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
            _ => panic!("Expected Array"),
        }
    }

    #[test]
    fn test_parse_empty_array() {
        let mut parser = Parser::new();
        let result = parser.parse(b"*0\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Array(arr) => assert_eq!(arr.len(), 0),
            _ => panic!("Expected empty Array"),
        }
    }

    #[test]
    fn test_parse_null_array() {
        let mut parser = Parser::new();
        let result = parser.parse(b"*-1\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Null => {}
            _ => panic!("Expected Null"),
        }
    }

    #[test]
    fn test_parse_mixed_array() {
        let mut parser = Parser::new();
        let result = parser.parse(b"*3\r\n:1\r\n+OK\r\n$5\r\nhello\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Array(arr) => {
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
            _ => panic!("Expected Array"),
        }
    }

    #[test]
    fn test_parse_incomplete_data() {
        let mut parser = Parser::new();
        let result = parser.parse(b"+OK");
        assert!(result.is_none());
        // Add the rest of the data
        let result = parser.parse(b"\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::SimpleString(s) => assert_eq!(s, "OK"),
            _ => panic!("Expected SimpleString"),
        }
    }

    #[test]
    fn test_parse_redis_command() {
        let mut parser = Parser::new();
        // Typical Redis command: *3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n
        let result = parser.parse(b"*3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n");
        assert!(result.is_some());
        match result.unwrap() {
            RESPValue::Array(arr) => {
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
            _ => panic!("Expected Array"),
        }
    }

    #[test]
    fn test_parse_multiple_messages() {
        let mut parser = Parser::new();
        let result1 = parser.parse(b"+OK\r\n+PONG\r\n");
        assert!(result1.is_some());
        match result1.unwrap() {
            RESPValue::SimpleString(s) => assert_eq!(s, "OK"),
            _ => panic!("Expected SimpleString"),
        }

        let result2 = parser.parse(b"");
        assert!(result2.is_some());
        match result2.unwrap() {
            RESPValue::SimpleString(s) => assert_eq!(s, "PONG"),
            _ => panic!("Expected SimpleString"),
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
        let parsed = parser.parse(&serialized).unwrap();
        match parsed {
            RESPValue::SimpleString(s) => assert_eq!(s, "PONG"),
            _ => panic!("Expected SimpleString"),
        }
    }

    #[test]
    fn test_roundtrip_bulk_string() {
        let original = RESPValue::BulkString(b"test data".to_vec());
        let serialized = original.serialize();
        let mut parser = Parser::new();
        let parsed = parser.parse(&serialized).unwrap();
        match parsed {
            RESPValue::BulkString(bytes) => assert_eq!(bytes, b"test data"),
            _ => panic!("Expected BulkString"),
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
        let parsed = parser.parse(&serialized).unwrap();
        match parsed {
            RESPValue::Array(arr) => {
                assert_eq!(arr.len(), 3);
                match &arr[0] {
                    RESPValue::BulkString(bytes) => assert_eq!(bytes, b"SET"),
                    _ => panic!("Expected BulkString"),
                }
            }
            _ => panic!("Expected Array"),
        }
    }
}
