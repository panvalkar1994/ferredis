mod parser;
pub mod serialize;
mod value;

pub use parser::Parser;
pub use value::{ParseResult, RESPValue};

#[cfg(test)]
mod tests {
    use crate::resp::serialize::Serialize;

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
            ParseResult::Incomplete => {}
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
