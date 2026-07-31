use std::env;

mod decode;
mod types;

use decode::{decode, parse_hex};
use types::{AbiType, DecodeError};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    std::process::exit(run(&args));
}

fn run(args: &[String]) -> i32 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{}", usage());
        return 0;
    }
    if args.len() != 2 {
        eprintln!("{}", usage());
        return 2;
    }
    let types = match parse_types(&args[0]) {
        Ok(types) => types,
        Err(error) => {
            eprintln!("error: {error}");
            return 2;
        }
    };
    let data = match parse_hex(&args[1]) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("error: {error}");
            return 2;
        }
    };
    match decode(&types, &data) {
        Ok(values) => {
            for (ty, value) in types.iter().zip(values) {
                println!("{} {}", ty.name(), value);
            }
            0
        }
        Err(error) => {
            eprintln!("error: {error}");
            1
        }
    }
}

fn parse_types(input: &str) -> Result<Vec<AbiType>, DecodeError> {
    input.split(',').map(AbiType::parse).collect()
}

fn usage() -> String {
    format!(
        r#"usage: {} <types> <hex-data>
types: comma-separated uint256,address,bool,bytes32
example: {} uint256,address 0x00"#,
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_NAME")
    )
}
