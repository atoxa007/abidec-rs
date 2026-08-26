# abidec-rs

Decode static ABI return data without a web3 dependency. The decoder takes a comma-separated type list and a hex payload, then prints one value per line.

## Quick start

```sh
cargo run -- uint256,address 0x0000000000000000000000000000000000000000000000000000000000000001000000000000000000000000000000000000000000000000000000000000002a
```

Output:

```text
uint256 1
address 0x000000000000000000000000000000000000002a
```

## Inputs

| input | meaning |
| --- | --- |
| `types` | comma-separated static types: `uint256`, `address`, `bool`, `bytes32` |
| `hex-data` | ABI return data as hex, with or without `0x` |
| `-h`, `--help` | print usage and exit 0 |

The payload must contain exactly one 32-byte word per type. Extra words are rejected so a bad offset does not silently decode the wrong slot.

## Output

Each line is `<type> <value>`.

- `uint256` prints base-10
- `address` prints lowercase `0x` hex
- `bool` prints `true` or `false`
- `bytes32` prints lowercase `0x` hex

## Exit codes

| code | meaning |
| --- | --- |
| 0 | decoded |
| 1 | decode failure |
| 2 | usage or input parse failure |

## Tests

```sh
cargo test
```

Inline tests cover decimal conversion, address padding, bool bounds, hex parsing, and length checks.

## Limits

Only static types are supported. Dynamic arrays, tuples, strings, and nested offsets are out of scope for this pass.
