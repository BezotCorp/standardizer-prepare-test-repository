# Standardizer Prepare Test Repository

Prepare real Git repositories for Standardizer integration testing.

## Installation

Download the precompiled archive corresponding to your operating
system and architecture from the
[GitHub releases](https://github.com/BezotCorp/standardizer-prepare-test-repository/releases/latest).

Extract the executable and place it in a directory included in your PATH.

| Operating system | Architectures |
| ---------------- | ------------- |
| Linux            | x86_64, ARM64 |
| Windows          | x86_64, ARM64 |
| macOS            | x86_64, ARM64 |

Verify the installed version:

```sh
standardizer-prepare-test-repository --version
```

If no compatible precompiled binary is available, install from source:

```sh
cargo install standardizer-prepare-test-repository --locked
```

## Usage

```sh
standardizer-prepare-test-repository --initiate <scenario>
```

The command creates a temporary Git repository and prints its path.

To display the installed version:

```sh
standardizer-prepare-test-repository --version
standardizer-prepare-test-repository -V
```

## Scenarios

| Scenario    | Description                       |
| ----------- | --------------------------------- |
| `untracked` | Untracked files                   |
| `tracked`   | Files added to the Git index      |
| `unstaged`  | Files with unstaged modifications |
| `partial`   | Partially staged modifications    |
| `conflict`  | Unresolved Git merge conflicts    |
| `invalid`   | Invalid Rust source code          |

## Configuration scenarios

These scenarios target Standardizer 1.1.0.

| Scenario                          | Description                                     |
| --------------------------------- | ----------------------------------------------- |
| `configuration-team`              | Valid team configuration added to the Git index |
| `configuration-developer`         | Valid untracked developer configuration         |
| `configuration-both`              | Team and developer configurations               |
| `configuration-invalid`           | Malformed team configuration                    |
| `configuration-tracked-developer` | Developer configuration added to the Git index  |

The original scenarios do not contain Standardizer configuration files.

Every scenario uses an isolated Git initialization.
Without project arguments, the historical Cargo project is preserved.

## Project layouts

Project arguments are independent of the Git scenario:

```sh
standardizer-prepare-test-repository --initiate tracked --no-cargo

standardizer-prepare-test-repository --initiate tracked --crate first 2024 --crate second 2024

standardizer-prepare-test-repository --initiate tracked --workspace 2024 --crate first inherit --crate second 2024
```

Repeat `--crate <directory> <edition>` to create independent crates.
Use `--workspace <edition>` to group them in a Cargo workspace.
Official Rust edition support starts with 2024.
Earlier editions are accepted, but their compatibility is not guaranteed.
The preparer accepts any four-digit numeric edition without imposing
a minimum or maximum year. Cargo determines whether the requested
edition is supported by the installed toolchain.
The `inherit` edition requires a workspace.

Use `--crate . 2024` to create a root crate, optionally alongside nested
independent crates. A virtual workspace cannot contain a root crate.

Generated crate manifests and Rust sources are committed during repository
initialization. The `tracked` scenario additionally modifies and stages
the generated Rust sources in every declared crate.
Existing Git scenarios retain their original root-level fixtures and operations.
Repository-local hooks, commit signing and external exclusion rules are disabled
during preparation.

The generated repository remains available after the command exits.
Its removal is the responsibility of the caller.

## Deletion scenarios

| Scenario                     | Description                                             |
| ---------------------------- | ------------------------------------------------------- |
| `deletion-unstaged`          | A tracked file deleted from the working tree            |
| `deletion-staged`            | A deletion already staged in the Git index              |
| `deletion-with-modification` | An unstaged deletion alongside an unstaged modification |
| `deletion-with-untracked`    | An unstaged deletion alongside an untracked file        |

Each scenario contains committed Rust fixtures and prepares only the initial
Git state. Standardizer is responsible for deciding how to handle deletions.

## Development

```sh
./scripts/bootstrap.sh
cargo check --locked
cargo test --locked
```

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
