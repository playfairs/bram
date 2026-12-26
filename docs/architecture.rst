Bram architecture
=================

The frontend tokenizes and parses Atom files into an AST. It resolves
functions and imports, checks types and mutability, and lowers
expressions and control flow to AIR. AIR verifies signatures, types,
control flow and definite definitions.

Direct execution converts each function's blocks to linear bytecode
with jump offsets. The interpreter evaluates this sequence using the
standard library for runtime calls.

The native backend translates AIR to Cranelift IR, emits a host object
file and invokes the system linker. The compiler embeds static archives
built from ATR and the standard library. It writes them to a temporary
directory for linking. The generated executable does not refer to Bram.

Arrays and structs use immutable storage in the native value store.
The compiler releases that storage after main returns. The interpreter
uses owned values. Strings point to immutable UTF-8 data in native code.
Enums use integer tags with nominal types in AIR.

Semantic analysis and type checking currently run during lowering.
JIT compilation is a possible future execution strategy. The native
target is the host target. Cross compilation requires runtime archives
and a linker for the selected target.

Source layout
-------------

The binary entry point lives in ``src/main.rs``. The remaining modules
group code by responsibility.

``src/cli`` parses command options, displays help and handles formatting,
cleanup and test discovery. ``src/project`` loads source files and links
native executables.

``src/frontend`` contains the lexer, syntax tree, parser and type
registry. Lowering checks types and scopes while constructing AIR.
The frontend module coordinates compilation and verifies the result.

``src/backend`` emits native objects with Cranelift. Its modules handle
ABI types, runtime imports, string data, function emission and the
native entry point.

``src/vm`` converts AIR to bytecode and runs it using call frames.
Its imports module connects bytecode calls to the standard library.

``src/tools`` contains source formatting, API documentation generation,
test file discovery and build artifact records.
