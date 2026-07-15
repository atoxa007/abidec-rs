use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Address,
    Bool,
    Bytes32,
}

impl AbiType {
    pub fn parse(name: &str) -> Result<Self, DecodeError> {
        match name {
            "uint256" => Ok(Self::Uint256),
            "address" => Ok(Self::Address),
            "bool" => Ok(Self::Bool),
            "bytes32" => Ok(Self::Bytes32),
            other => Err(DecodeError::UnsupportedType(other.to_string())),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Uint256 => "uint256",
            Self::Address => "address",
            Self::Bool => "bool",
            Self::Bytes32 => "bytes32",
        }
    }
}

impl fmt::Display for AbiType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    UnsupportedType(String),
    InvalidHex,
    BadLength { expected: usize, actual: usize },
    NonZeroPadding(&'static str),
    InvalidBool(u8),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedType(name) => write!(f, "unsupported type: {name}"),
            Self::InvalidHex => f.write_str("invalid hex input"),
            Self::BadLength { expected, actual } => {
                write!(f, "expected {expected} bytes, got {actual}")
            }
            Self::NonZeroPadding(kind) => write!(f, "{kind} has non-zero padding"),
            Self::InvalidBool(byte) => write!(f, "invalid bool byte: {byte}"),
        }
    }
}

impl std::error::Error for DecodeError {}
