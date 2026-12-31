# Bram 2.1

**Bram** is the second compiler for **Atom**, the Atomic Programming Language.

It checks sources using AIR, executes bytecode directly and generates
native executables linked with ATR and the Atom standard library.

**Bram 2.1** is intended to be a stable, fully featured compiler for **Atom**,
written in Rust. Its primary goal is to provide a complete and reliable
foundation for the language, implementing all necessary functionality
without leaving essential features behind.

The long-term vision for **Bram** is to establish a sufficiently mature and
stable compiler that can eventually be used to develop a new compiler for
**Atom**, written entirely in Atom itself. This would allow Atom to become a
self-hosting language, capable of compiling and maintaining its own compiler
without relying on the original Rust implementation.

For now, the focus remains entirely on **Bram**: achieving feature completeness,
stability, correctness, and a reliable foundation for Atom's future development.

## Development

Nox uses Cargo for Rust targets. The noxfile provides build, release, check, test, formatting and package tasks.

The Nix flake builds and tests the project independently.

The root `VERSION` file is the source of truth for Bram's version. After changing it, run:

```sh
cargo xtask sync-version
```

This updates Cargo and Nox package metadata.

`bram version` reads the version at build time.

## Limitations

Native builds target the host and require a C linker. ARM64 macOS has been verified. Other hosts and cross compilation remain unverified.

Floating point, pointers, enum payloads, pattern matching and JIT are planned.