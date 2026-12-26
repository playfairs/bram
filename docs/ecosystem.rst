Workspace assessment
===================

Adam
----

Adam 1.1 is a Cargo workspace containing compiler, AIR, runtime and
standard crates. The frontend has a handwritten lexer and parser and
lowers directly to AIR. It recognizes functions, locals, control flow,
imports and a wider set of type names than the backend implements.
Several lowering paths assume i32, including local loads and calls.
Mutability and function signatures are not fully checked.

The backend writes Apple ARM64 assembly and invokes clang. It searches
relative paths for runtime and standard archives and compiles for arm64
explicitly. The run command builds a temporary executable. AIR validates
block terminators and branch targets and provides basic optimization
passes. Its representation does not enforce complete value typing.

ATR provides allocation with explicit size and alignment, byte I/O,
process access, lifecycle and panic operations. The standard crate
exports Rust functions for I/O, math, memory, strings and process
operations. Its Atom declarations are broader than the verified native
examples. The frontend maps qualified calls to native symbols and adds
lengths for literal I/O strings. Runtime argument strings are allocated
on each argv query in Adam's implementation.

Bram preserves the source conventions for the implemented subset and
uses explicit types, scoped bindings, shared control flow and runtime
calls. It does not change Adam. Fixed arrays, value structs and unit enums are now supported. Pointers,
floating point and the full standard API need further design and tests.

Nox
---

The workspace Nox is the Rust build system. Its nox.build is a declarative
project and target format; noxfile defines shell tasks. Its Rust rider
detects Cargo.toml and builds through Cargo, copying the requested artifact
by target name. A setup directory is required before nox build. Task
commands are executed through the platform shell. Nox does not model
Cargo dependency graphs itself.

Website and assets
------------------

The website is a Next.js site with pages for Adam, AIR, ATR, the language
and standard library. It uses shared navigation and existing logo assets.
The compiler page now describes Bram and the Adam page retains the
historical overview. AIR and ATR assets are available in the assets
repository; no Bram logo is assumed.
