Bram 2.1
========

Bram is the second generation Atomic Compiler for Atom. It checks
source programs using AIR, executes bytecode directly and generates
native executables linked with ATR and the Atom standard library.

Getting started
---------------

Install stable Rust with Cargo and a host C compiler/linker. The custom
Nox Build System is used for project workflows. Alternatively, enter
``nix develop`` to obtain the tools, or run ``nix build`` to package Bram.
Bram includes version-pinned release snapshots of AIR, ATR and the
standard library in ``vendor``. No sibling checkout is needed.

Build and test from this repository::

   nox setup build
   nox build
   nox test
   build/debug/bram/bram version
   cargo test --locked

Add the built executable to your PATH and run an example::

   export PATH="$PWD/build/debug/bram:$PATH"

   bram check examples/sum.atom
   bram run examples/sum.atom
   bram build examples/sum.atom -o sum
   ./sum

Pass arguments after ``--`` when running a program::

   bram run examples/args.atom -- arg1 arg2 arg3
   bram build examples/args.atom -o args
   ./args arg1 arg2 arg3

Both forms print each argument on its own line.

Use ``bram shell`` for direct host-shell execution::

   bram shell "printf 'hello from shell\\n'"
   bram sh echo hello

The ``atom`` executable is a separate Atom shell::

   atom
   atom -c 'import std.io; io.println("hello");'
   atom examples/sum.atom

Both sum executions print ``sum is ten``. The native executable uses host
system libraries and does not require Bram. Examples also demonstrate
modules, strings, arrays, structs and enums in ``examples/modules.atom``
and ``examples/values.atom``.

Writing Atom
------------

A program defines an entry point returning i32::

   fn main() -> i32 {
       return 0;
   }

The supported subset includes i32, bool, str, fixed arrays, value
structs, unit enums, functions, lexical scopes, imports and control flow.
The standard modules provide text output, integer math and string
operations. See ``docs/language.rst`` for semantics and planned features.

Commands
--------

``bram check FILE`` checks a program. ``bram run FILE`` executes bytecode.
``bram build FILE`` and ``bram compile FILE`` generate an executable.
Use ``-o PATH`` to select its location and ``-O`` to enable optimization.
``bram targets`` lists the host target.

``bram inspect FILE`` and ``bram emit-air FILE`` display AIR.
``bram emit-bytecode FILE`` displays bytecode. ``bram test FILE`` runs
functions named test_ with no parameters and a bool result. Without a
file, ``bram test`` discovers Atom files under ``tests``.

``bram fmt FILE`` prints indentation formatting. Use ``--write`` to
update the file or ``--check`` to check it. ``bram doc FILE`` prints
reStructuredText API documentation and accepts ``-o PATH``. Without a
file, fmt and doc use main.atom or src/main.atom. ``bram clean FILE``
removes an unchanged recorded build artifact. Use the same ``-o PATH``
when cleaning a custom output.

Shell completion
----------------

Bram completes commands, options, Atom files and the host target in zsh,
bash and fish. Nix packages install completion files under ``share``.

For the current bash session, run::

   source <(bram completions bash)

For the current fish session, run::

   bram completions fish | source

For zsh, place the generated file in a directory on ``fpath`` before
running ``compinit``::

   mkdir -p ~/.local/share/zsh/site-functions
   bram completions zsh > ~/.local/share/zsh/site-functions/_bram

Add these lines to your zsh configuration before ``compinit`` if that
directory is not already on ``fpath``::

   fpath=(~/.local/share/zsh/site-functions $fpath)
   autoload -Uz compinit
   compinit

Use ``bram help COMMAND`` for command help. ``bram inspect FILE`` and
``bram emit-air FILE`` show a compact representation. Pass ``--raw`` to
display the Rust debug representation. Bytecode output uses instruction
addresses and the same value notation.

Development
-----------

Nox uses Cargo for Rust targets. The noxfile provides build, release,
check, test, formatting and package tasks. The Nix flake builds and
tests the project independently. See ``docs/architecture.rst`` and
``docs/releases.rst`` for integration and dependency maintenance.
The root ``VERSION`` file is the source of truth for Bram's version.
After changing it, run ``cargo xtask sync-version`` to update Cargo and
Nox package metadata. ``bram version`` reads the version at build time.

Limitations
-----------

Native builds target the host and require a C linker. ARM64 macOS has
been verified. Other hosts and cross compilation remain unverified.
Floating point, pointers, enum payloads, pattern matching and JIT are
planned. See LICENSE for Apache-2.0 terms.

Disclaimer
----------

This code is shit and I made this in like 6 hours off no sleep, I need
energy drinks and stuff