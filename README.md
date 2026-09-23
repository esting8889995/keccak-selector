# keccak-selector

A small Rust CLI that computes Ethereum function selectors from signatures. It uses a local Keccak-256 implementation, so there are no crates to install and no network calls.

## Quick start

```sh
cargo run -- "transfer(address,uint256)"
```

Sample output:

```text
0xa9059cbb  transfer(address,uint256)
```

You can pass more than one signature:

```sh
cargo run -- "balanceOf(address)" "approve(address,uint256)"
```

```text
0x70a08231  balanceOf(address)
0x095ea7b3  approve(address,uint256)
```

## What it does

- Normalizes a signature by removing whitespace.
- Hashes the normalized text with Keccak-256.
- Prints the first four bytes as a lowercase 0x-prefixed selector.
- Keeps the original signature beside the selector for readability.

The selector is the same four bytes that Solidity puts in calldata before the ABI-encoded arguments.

## Usage

```text
selector <signature> [signature ...]
```

Examples:

```sh
cargo run -- "transfer(address,uint256)"
cargo run -- "transfer( address, uint256 )"
```

Both examples produce `0xa9059cbb`.

## Options and exit codes

This tool has no flags beyond `--help` / `-h`. It reads signatures from argv.

| Case | Exit code |
| --- | --- |
| Selector printed | 0 |
| No arguments | 2 |
| Signature without `(` or ending `)` | 2 |

Invalid input is reported on stderr.

## How it works

`src/keccak.rs` implements the Keccak-f[1600] permutation and the Keccak-256 sponge. `src/selector.rs` normalizes the signature, hashes it, and returns the first four bytes. `src/main.rs` handles argument parsing and output.

The code uses only the Rust standard library. `Cargo.toml` has an empty `[dependencies]` section.

## Project layout

```text
src/keccak.rs    Keccak-256 sponge and permutation
src/selector.rs  signature normalization and selector helpers
src/main.rs      command-line entry point
```

## Development and tests

```sh
cargo fmt
cargo test
cargo run -- "transfer(address,uint256)"
```

The unit tests check known selectors, whitespace handling, and the Keccak digest for empty input.

## Limitations

- The CLI expects human-readable signatures, not ABI JSON.
- It does not decode calldata or look up selectors online.
- Whitespace is removed before hashing; use canonical Solidity type names.

## License

MIT. See `LICENSE`.
