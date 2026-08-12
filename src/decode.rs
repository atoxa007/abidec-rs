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

#[cfg(test)]
mod tests {
    use super::{decode, parse_hex};
    use crate::types::{AbiType, DecodeError};

    fn word() -> [u8; 32] {
        [0u8; 32]
    }

    #[test]
    fn decodes_uint256_as_decimal() {
        let mut data = word();
        data[30] = 1;
        data[31] = 0;
        assert_eq!(decode(&[AbiType::Uint256], &data).unwrap(), vec!["256"]);
    }

    #[test]
    fn decodes_address() {
        let mut data = word();
        data[31] = 0x2a;
        assert_eq!(
            decode(&[AbiType::Address], &data).unwrap(),
            vec!["0x000000000000000000000000000000000000002a"]
        );
    }

    #[test]
    fn rejects_dirty_address_padding() {
        let mut data = word();
        data[0] = 1;
        assert_eq!(
            decode(&[AbiType::Address], &data),
            Err(DecodeError::NonZeroPadding("address"))
        );
    }

    #[test]
    fn decodes_bool() {
        let mut data = word();
        data[31] = 1;
        assert_eq!(decode(&[AbiType::Bool], &data).unwrap(), vec!["true"]);
    }

    #[test]
    fn rejects_bad_bool_byte() {
        let mut data = word();
        data[31] = 2;
        assert_eq!(
            decode(&[AbiType::Bool], &data),
            Err(DecodeError::InvalidBool(2))
        );
    }

    #[test]
    fn parses_prefixed_hex() {
        assert_eq!(parse_hex("0x00ff").unwrap(), vec![0x00, 0xff]);
    }

    #[test]
    fn rejects_odd_hex() {
        assert_eq!(parse_hex("0x0"), Err(DecodeError::InvalidHex));
    }

    #[test]
    fn rejects_wrong_length() {
        let data = [0u8; 31];
        assert_eq!(
            decode(&[AbiType::Uint256], &data),
            Err(DecodeError::BadLength { expected: 32, actual: 31 })
        );
    }
}
