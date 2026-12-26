pub(super) fn show() {
    print!(
        r#"Bram, The second generation Atomic Compiler.

Usage: bram <COMMAND> [OPTIONS]

Commands:
  build, compile    Compile an Atom program to a native executable
  run               Execute an Atom program using bytecode
  check             Check a program for errors
  test              Run Atom tests
  fmt               Format an Atom source file
  doc               Generate reStructuredText API documentation
  inspect           Display the intermediate representation
  emit-air          Display AIR
  emit-bytecode     Display bytecode
  clean             Remove a recorded build artifact
  targets           List supported compilation targets
  version           Print the Bram version
  help              Show this help

Options:
  -h, --help          Show this help
  --version           Print the Bram version
  -o, --output PATH   Select the output path
  -O                  Enable optimization
  --target TRIPLE     Select the compilation target
  -- ARG...           Pass arguments to a program with run

Examples:
  bram run main.atom -- arg1 arg2
  bram build main.atom -o program
"#
    );
}
