Atom language specification
===========================

Version 2.1
-----------

This specification defines the supported Bram language subset. Programs use
UTF-8 source files ending in .atom or .atm. Features marked planned have
no accepted syntax in this version.

Lexical rules
-------------

Identifiers consist of ASCII letters, digits and underscores and begin
with a letter or underscore. Whitespace separates tokens when necessary.
A double slash begins a comment ending at the next newline. Decimal,
0x hexadecimal and 0b binary integer literals must fit in i32. String
literals use double quotes and support the escapes \\n, \\r, \\t,
\\\\ and \\". A literal cannot contain an unescaped newline.

Types and values
----------------

i32 is a signed 32 bit integer. bool contains true or false. str is an
immutable UTF-8 byte sequence. string is an alias for str. void denotes
the absence of a result and cannot be stored in a local.

Fixed arrays use [T; N] with a constant length from 1 through 4096. Array literals
use [a, b, c] and require elements of the same type. Indexing starts
at zero. An index must be i32. An out of bounds index terminates execution
with status 255 and a diagnostic.

Struct declarations use struct Point { x: i32, y: i32 }. Fields have
declared types and are initialized by name in a literal such as
Point { x: 1, y: 2 }. Field order in literals may differ from the declaration.
Missing, repeated and unknown fields are errors. Field access uses p.x.

Enums declare named unit variants with enum Color { Red, Blue }.
A variant is written Color.Red. Enum values are nominal and support
equality with values of the same enum. Payloads and pattern matching
are planned.

Arrays and structs have value semantics. Assignment and argument passing
preserve the original value. Field and index access return values.
Aggregate updates currently use whole value assignment. Recursive value
types are rejected.

Expressions
-----------

Operators in increasing precedence are ||, &&, == and !=, ordered
comparisons, + and -, then *, / and %. Parentheses group expressions.
Unary minus and boolean negation bind more tightly than binary operators. Binary operators
associate to the left. Boolean operators short circuit from left to right.
Operands and function arguments are evaluated from left to right.

Integer arithmetic wraps at 32 bits. Division truncates toward zero.
The minimum i32 divided by minus one wraps. Division by zero terminates
execution with status 255. Equality supports integers, booleans, strings
and matching enum types. String equality compares bytes.

Bindings and control flow
-------------------------

A let binding is immutable unless declared with let mut. A binding
requires an initializer. An optional type annotation must match the
initializer. Blocks introduce lexical scopes. A nested binding may
shadow an outer binding. Assignment requires a mutable binding of the
same type.

if and while conditions must be bool. An if may have an else block.
loop repeats its body. break and continue apply to the nearest loop.
A nonvoid function must return a value on every reachable path.

Functions
---------

Functions declare parameter types and a result type. Parameters are
immutable. Calls check argument count and types. Functions may call
one another and may recurse. The entry point is fn main() -> i32.
The returned integer becomes the process status on the host.

Modules
-------

An import such as import helpers; resolves helpers.atom or helpers.atm
beside the entry file. Calls use helpers.name(...). Standard modules
use import std.io;, import std.math;, import std.strings; and import std.args;.
The strings module provides length and equal. Length counts UTF-8 bytes. The process module
provides run(executable, argument, extra) for fixed subprocess arguments and
shell(command) for direct ``/bin/sh -c`` execution. Shell command output is inherited,
and the result is the host process status. Import names are checked
before lowering.

The args module provides count() and get(index). Arguments exclude the
executable name and use zero-based indexing. Invalid indices terminate
execution with status 255. Non-UTF-8 arguments are decoded with replacement
characters. Pass arguments to direct execution after ``--``, as in
``bram run main.atom -- first second``. Native executables receive their
arguments from the host operating system.

Type names are unique across the compilation. Imported functions use the
source file name as their qualifier. The optional pub marker is currently
accepted without restricting access to other modules.

Runtime and execution
---------------------

bram run executes linear bytecode produced from verified AIR.
bram build generates host machine code and links ATR and the standard
library into a standalone executable. Both paths share type checking
and AIR. Native execution requires the host system libraries.

Native aggregate storage lives until program termination. Values are
immutable in storage and local assignment replaces the value. Strings
are immutable and literals have static storage. Explicit ATR allocation
requires matching size and alignment when freeing memory.

Planned work
------------

Floating point, other integer widths, pointers, aggregate mutation,
enum payloads, pattern matching, general package imports and cross
compilation remain planned. JIT compilation is an optional future
execution strategy.

Compatibility with Adam
-----------------------

Adam 1.1 recognizes additional scalar type names, pointers and loop
syntax. Its lowering often assumes i32 and its backend targets Apple
ARM64. Bram checks types and mutability and rejects unsupported syntax.
The initial standard math API uses i32, while Adam declared i64.
The supported subset and ATR-ABI are versioned explicitly.
