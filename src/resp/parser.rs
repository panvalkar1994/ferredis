use super::value::{ParseError, ParseResult, RESPValue};
use log::debug;

pub struct Parser {
    pos: usize,
}

impl Parser {
    pub fn new() -> Self {
        Parser { pos: 0 }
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
        debug!(
            "Parsing value at pos {}: {}",
            self.pos,
            String::from_utf8_lossy(&buf[self.pos..])
        );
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
                self.parse_length(buf)
                    .map(|n| RESPValue::Integer(n as i64))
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
                    return String::from_utf8(result)
                        .ok()
                        .map(RESPValue::Error)
                        .ok_or(ParseError::Incomplete);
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
                    return String::from_utf8(result)
                        .ok()
                        .map(RESPValue::SimpleString)
                        .ok_or(ParseError::Incomplete);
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
                    return String::from_utf8(length_str)
                        .ok()
                        .and_then(|s| s.parse::<i32>().ok())
                        .ok_or(ParseError::Incomplete);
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
