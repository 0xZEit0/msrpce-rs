# msrpce-ndr

`msrpce-ndr` is a Rust implementation of Microsoft RPC Network Data
Representation (NDR). It provides binary serialization and deserialization for
NDR32 and NDR64 payloads, with helpers for common MS-RPCE constructs such as
data representation (DREP), conformant arrays, varying arrays, strings, unions,
and pointers.

The crate focuses on the NDR payload layer. It does not implement the full RPC
transport, bind, authentication, or PDU state machine.

## Installation

```toml
[dependencies]
msrpce-ndr = { version = "0.1.0", features = ["derive"] }
```

The Cargo package name is `msrpce-ndr`; the Rust import path is
`msrpce_ndr`.

## Quick Start

For the default Windows-compatible NDR32 encoding, use the shortcut functions
`to_ndr` and `from_ndr`:

```rust
use msrpce_ndr::{from_ndr, to_ndr, NdrDeserialize, NdrSerialize};

#[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
struct Header {
    version: u32,
    flags: u16,
}

let value = Header {
    version: 1,
    flags: 0x20,
};

let bytes = to_ndr(&value)?;
let decoded: Header = from_ndr(&bytes)?;

assert_eq!(value, decoded);
# Ok::<(), msrpce_ndr::NdrError>(())
```

Use `Ndr` directly when you need to keep a reusable context or choose a
non-default transfer syntax/data representation:

```rust
use msrpce_ndr::{Ndr, NdrDeserialize, NdrSerialize};

#[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
struct Header {
    version: u32,
    flags: u16,
}

let value = Header {
    version: 1,
    flags: 0x20,
};

let bytes = Ndr::new().serialize(&value)?;
let decoded: Header = Ndr::new().deserialize(&bytes)?;

assert_eq!(value, decoded);
# Ok::<(), msrpce_ndr::NdrError>(())
```

`to_ndr(value)` is equivalent to `Ndr::new().serialize(value)`.
`from_ndr(bytes)` is equivalent to `Ndr::new().deserialize(bytes)`.

## Choosing a Transfer Syntax

`Ndr::new()` uses the Windows default data representation and NDR32 transfer
syntax. Use `Ndr::new_ndr64()` for NDR64 payloads, or build a custom context
with `with_drep`, `with_syntax`, or `with_drep_and_syntax`.

```rust
use msrpce_ndr::{Ndr, TransferSyntax};

let ndr32 = Ndr::new();
let ndr64 = Ndr::new_ndr64();
let explicit = Ndr::with_syntax(TransferSyntax::Ndr64);
```

## Derived Implementations

Enable the default `derive` feature to use `#[derive(NdrSerialize,
NdrDeserialize)]` on structs and enums.

```rust
use msrpce_ndr::{NdrDeserialize, NdrSerialize};

#[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
#[ndr(tag_type = u32)]
enum Status {
    #[ndr(tag = 0)]
    Ok,
    #[ndr(tag = 1)]
    Error(u32),
}

#[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
struct Request {
    request_id: u32,
    status: Status,
}
```

Enum derives require an explicit NDR discriminant type on the enum and one
`#[ndr(tag = ...)]` value per variant.

## Supported Building Blocks

- Primitive integers, floats, booleans, chars, and uninterpreted octets.
- Fixed, conformant, varying, and conformant-varying arrays.
- ASCII NDR strings and UTF-16 wide strings through `NdrString` and
  `NdrWString`.
- Reference, unique, full, and embedded pointer helpers.
- NDR unions represented as Rust enums with derive attributes.
- NDR pipes for NDR32 payloads.
- DREP parsing and serialization for byte order, character format, and floating
  point format.

## Pointers

Pointer serialization uses the cursor's deferred-write queue where MS-RPCE
requires referents to be emitted after the immediate structure body.

```rust
use msrpce_ndr::{NdrDeserialize, NdrSerialize, UniquePtr};

#[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
struct MaybeName {
    id: u32,
    name: UniquePtr<String>,
}
```

Use the pointer type that matches the IDL contract you are encoding:
`RefPtr<T>` for non-null reference pointers, `UniquePtr<T>` for nullable unique
pointers, and `FullPtr<T>` when full-pointer referent identity is needed.

## Safety and Robustness

- Runtime-sized collections are capped by `DEFAULT_MAX_COLLECTION_COUNT` to
  avoid unbounded allocations from hostile input.
- Deserialization reports trailing bytes, invalid counts, alignment issues, and
  unsupported transfer syntax/data representation combinations.
- The repository includes unit tests, integration tests, property tests, and
  fuzz targets for broad wire-format coverage.

## Current Limits

- The crate handles NDR payload serialization, not the complete MS-RPCE PDU
  protocol.
- NDR64 pipe support is currently rejected explicitly.
- The derive macros cover common struct and enum layouts; complex IDL-specific
  cases may still need manual `NdrSerialize` and `NdrDeserialize`
  implementations.

## Development

```bash
cargo test
cargo test --manifest-path derive/Cargo.toml
cargo test --manifest-path fuzz/Cargo.toml --no-default-features
```

Publishing requires the derive crate to exist on crates.io before the main
crate can be verified, because Cargo removes local `path` dependencies during
publication:

```bash
cargo publish -p msrpce-ndr-derive
cargo publish -p msrpce-ndr
```

Useful examples live in `examples/`:

```bash
cargo run --example basic
cargo run --example derive
cargo run --example ndr64
```

## License

Licensed under either of:

- Apache License, Version 2.0
- MIT license
