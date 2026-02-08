use super::value::RESPValue;
use log::debug;

pub trait Serialize {
    fn serialize(&self) -> Vec<u8>;
}

impl Serialize for RESPValue {
    fn serialize(&self) -> Vec<u8> {
        debug!("Serializing RESPValue: {:?}", self);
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
