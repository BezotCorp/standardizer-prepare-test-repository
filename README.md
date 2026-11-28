# Standardizer Prepare Test Repository

`standardizer-prepare-test-repository` creates Git repositories in controlled
states used by Standardizer tests.

It is internal development tooling and is not published on crates.io.

## Scenarios

- `untracked`
- `tracked`
- `unstaged`
- `partial`
- `conflict`
- `invalid`

## Usage

```sh
cargo run -- <scenario>
```

## Development

```sh
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
