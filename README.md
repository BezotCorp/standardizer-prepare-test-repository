# Standardizer Prepare Test Repository

Prepare real Git repositories for Standardizer integration testing.

## Installation

```sh
cargo install standardizer-prepare-test-repository --locked
```

## Usage

```sh
standardizer-prepare-test-repository <scenario>
```

The command creates a temporary Git repository and prints its path.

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

Every scenario uses an isolated Git initialization and a valid Cargo project.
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

Apache-2.0.
