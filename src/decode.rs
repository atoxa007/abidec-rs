use std::fmt::Write as _;

use crate::types::{AbiType, DecodeError};

pub fn parse_hex(input: &str) -> Result<Vec<u8>, DecodeError> {
    let raw = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input);
    if raw.len() % 2 != 0 {
        return Err(DecodeError::InvalidHex);
    }
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i < bytes.len() {
        let hi = nibble(bytes[i])?;
        let lo = nibble(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn nibble(byte: u8) -> Result<u8, DecodeError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(DecodeError::InvalidHex),
    }
}

pub fn decode(types: &[AbiType], data: &[u8]) -> Result<Vec<String>, DecodeError> {
    let expected = types.len() * 32;
    if data.len() != expected {
        return Err(DecodeError::BadLength {
            expected,
            actual: data.len(),
        });
    }
    types
        .iter()
        .enumerate()
        .map(|(index, ty)| decode_word(*ty, &data[index * 32..(index + 1) * 32]))
        .collect()
}

fn decode_word(ty: AbiType, word: &[u8]) -> Result<String, DecodeError> {
    match ty {
        AbiType::Uint256 => Ok(bytes_to_decimal(word)),
        AbiType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::NonZeroPadding("address"));
            }
            Ok(format!("0x{}", hex_lower(&word[12..])))
        }
        AbiType::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::NonZeroPadding("bool"));
            }
            match word[31] {
                0 => Ok("false".to_string()),
                1 => Ok("true".to_string()),
                byte => Err(DecodeError::InvalidBool(byte)),
            }
        }
        AbiType::Bytes32 => Ok(format!("0x{}", hex_lower(word))),
    }
}

fn bytes_to_decimal(bytes: &[u8]) -> String {
    let mut digits = vec![0u8];
    for byte in bytes {
        let mut carry = u32::from(*byte);
        for digit in digits.iter_mut() {
            let value = u32::from(*digit) * 256 + carry;
            *digit = (value % 10) as u8;
            carry = value / 10;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    let mut out = String::with_capacity(digits.len());
    for digit in digits.iter().rev() {
        out.push(char::from(b'0' + *digit));
    }
    out
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{:02x}", *byte);
    }
    out
}
