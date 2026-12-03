# List object file sections

Inspect a binary without executing it. Report file format, architecture and section names and byte sizes.

## Input

Pass the object file path. The example is a generated ELF64 relocatable object with a one-byte .text section.

## Run

```sh
cargo run --locked -- examples/minimal.elf </dev/null
```

Expected stdout:

```text
Elf X86_64
.shstrtab 17
.text 1
```

Run the tests with `cargo test --locked`.

## Current scope

The tool reads object and executable section tables. Dependency resolution and size attribution by symbol are future work.

## Input limits

File inputs must be regular files and are limited to 16 MiB per file.
