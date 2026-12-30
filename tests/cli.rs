use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("bram-test-{}-{n}-{id}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bram(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bram"))
        .args(args)
        .output()
        .unwrap()
}

fn check_equivalence(source: &str, helper: Option<&str>, code: i32, stdout: &str) {
    let tmp = Temp::new();
    let file = tmp.write("main.atom", source);
    if let Some(text) = helper {
        tmp.write("helpers.atom", text);
    }
    let direct = bram(&["run".as_ref(), file.as_os_str()]);
    assert_eq!(direct.status.code(), Some(code));
    assert_eq!(direct.stdout, stdout.as_bytes());
    for optimize in [false, true] {
        let exe = tmp.0.join(if optimize { "optimized" } else { "program" });
        let mut args: Vec<&std::ffi::OsStr> = vec![
            "build".as_ref(),
            file.as_os_str(),
            "-o".as_ref(),
            exe.as_os_str(),
        ];
        if optimize {
            args.push("-O".as_ref());
        }
        let build = bram(&args);
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let native = Command::new(exe).output().unwrap();
        assert_eq!(native.status.code(), Some(code));
        assert_eq!(native.stdout, direct.stdout);
        assert_eq!(native.stderr, direct.stderr);
    }
}

#[test]
fn minimal_executable() {
    check_equivalence("fn main() -> i32 { return 0; }", None, 0, "");
}

#[test]
fn modules_and_control_flow() {
    check_equivalence(
        "import helpers; import std.io; import std.math; fn main() -> i32 { let mut n = 0; while n < 3 { n += 1; } if helpers.twice(n) == 6 && math.max(n, 1) == 3 { io.println(\"ok\"); return 7; } else { return 1; } }",
        Some("pub fn twice(n: i32) -> i32 { return n * 2; }"),
        7,
        "ok\n",
    );
}

#[test]
fn short_circuit() {
    check_equivalence(
        "fn main() -> i32 { if false && 1 / 0 == 1 { return 1; } else { return 0; } }",
        None,
        0,
        "",
    );
}

#[test]
fn division_error() {
    check_equivalence("fn main() -> i32 { return 1 / 0; }", None, 255, "");
}

#[test]
fn rejects_type_errors() {
    let tmp = Temp::new();
    let file = tmp.write("main.atom", "fn main() -> i32 { let x = true; return x; }");
    let out = bram(&["check".as_ref(), file.as_os_str()]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("return type mismatch"));
}

#[test]
fn rejects_immutable_assignment() {
    let tmp = Temp::new();
    let file = tmp.write(
        "main.atom",
        "fn main() -> i32 { let x = 1; x = 2; return x; }",
    );
    let out = bram(&["check".as_ref(), file.as_os_str()]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("immutable"));
}

#[test]
fn output_without_newline() {
    check_equivalence(
        "import std.io; fn main() -> i32 { io.print(\"text\"); return 0; }",
        None,
        0,
        "text",
    );
}

#[test]
fn loop_control() {
    check_equivalence(
        "fn main() -> i32 { let mut n = 0; let mut sum = 0; loop { n += 1; if n == 2 { continue; } if n == 5 { break; } sum += n; } return sum; }",
        None,
        8,
        "",
    );
}

#[test]
fn aggregates_and_strings() {
    check_equivalence(
        r#"import std.io;
import std.strings;
struct Point { x: i32, y: i32 }
enum Color { Red, Blue }
fn shift(p: Point) -> Point { return Point { y: p.y, x: p.x + 2 }; }
fn main() -> i32 {
    let points: [Point; 2] = [Point { x: 1, y: 2 }, shift(Point { x: 3, y: 4 })];
    let i = 1;
    let p = points[i];
    let color = Color.Blue;
    let text = "héllo";
    if color == Color.Blue && p.x == 5 && strings.length(text) == 6 && text == "héllo" {
        io.println(text);
        return p.y;
    } else { return 1; }
}"#,
        None,
        4,
        "héllo\n",
    );
}

#[test]
fn aggregate_value_semantics() {
    check_equivalence(
        "struct Box { value: i32 } fn main() -> i32 { let mut a = Box { value: 2 }; let b = a; a = Box { value: 7 }; return b.value + a.value; }",
        None,
        9,
        "",
    );
}

#[test]
fn array_bounds() {
    check_equivalence(
        "fn main() -> i32 { let a = [3, 4]; return a[-1]; }",
        None,
        255,
        "",
    );
}

#[test]
fn nested_scopes() {
    check_equivalence(
        "fn main() -> i32 { let n = 3; { let n = 8; } return n; }",
        None,
        3,
        "",
    );
}

#[test]
fn string_comparisons() {
    check_equivalence(
        "import std.strings; fn same(a: str, b: str) -> bool { return a == b; } fn main() -> i32 { if same(\"a\", \"b\") || !false { return 0; } else { return 1; } }",
        None,
        0,
        "",
    );
}

#[test]
fn rejects_invalid_programs() {
    let cases = [
        (
            "fn main() -> i32 { let a = [1, true]; return 0; }",
            "same value type",
        ),
        ("fn main() -> i32 { let a = []; return 0; }", "array length"),
        (
            "struct P { x: i32 } fn main() -> i32 { let p = P { y: 2 }; return 0; }",
            "unknown field",
        ),
        (
            "struct P { x: i32 } fn main() -> i32 { let p = P {}; return 0; }",
            "missing struct field",
        ),
        (
            "struct P { x: P } fn main() -> i32 { return 0; }",
            "recursive value type",
        ),
        (
            "enum C { A, B } fn main() -> i32 { let c = C.D; return 0; }",
            "unknown variant",
        ),
        (
            "fn main() -> i32 { let a = [1]; return a[true]; }",
            "index must be i32",
        ),
        (
            "fn main() -> i32 { { let a = 1; } return a; }",
            "unknown local",
        ),
        (
            "fn f(a: bool) -> i32 { return 1; } fn main() -> i32 { return f(1); }",
            "wrong argument type",
        ),
        (
            "fn main() -> i32 { if true { return 1; } }",
            "missing return",
        ),
        ("fn main() -> i32 { return 1 + true; }", "invalid operands"),
        ("fn main() -> i32 { break; return 0; }", "outside loop"),
        (
            "fn main() -> i32 { return \"unterminated; }",
            "unterminated string",
        ),
    ];
    for (source, message) in cases {
        let tmp = Temp::new();
        let file = tmp.write("main.atom", source);
        let out = bram(&["check".as_ref(), file.as_os_str()]);
        assert!(!out.status.success(), "{source}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(message),
            "{source}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn developer_commands() {
    let tmp = Temp::new();
    let file = tmp.write("main.atom", "fn test_ok() -> bool {\nreturn true;\n}\n");
    let out = bram(&["test".as_ref(), file.as_os_str()]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 tests, 0 failed"));
    assert!(
        bram(&["fmt".as_ref(), file.as_os_str(), "--write".as_ref()])
            .status
            .success()
    );
    assert!(
        bram(&["fmt".as_ref(), file.as_os_str(), "--check".as_ref()])
            .status
            .success()
    );
    assert!(bram(&["doc".as_ref(), file.as_os_str()]).status.success());
    let out = bram(&["emit-bytecode".as_ref(), file.as_os_str()]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("return"));
}

#[test]
fn clean_preserves_changed_files() {
    let tmp = Temp::new();
    let file = tmp.write("main.atom", "fn main() -> i32 { return 0; }");
    let exe = tmp.0.join("program");
    assert!(
        bram(&[
            "build".as_ref(),
            file.as_os_str(),
            "-o".as_ref(),
            exe.as_os_str()
        ])
        .status
        .success()
    );
    fs::write(&exe, "changed").unwrap();
    assert!(
        !bram(&[
            "clean".as_ref(),
            file.as_os_str(),
            "-o".as_ref(),
            exe.as_os_str()
        ])
        .status
        .success()
    );
    assert!(exe.exists());
}

#[test]
fn cleans_build_artifact() {
    let tmp = Temp::new();
    let file = tmp.write("main.atom", "fn main() -> i32 { return 0; }");
    let exe = tmp.0.join("program");
    assert!(
        bram(&[
            "build".as_ref(),
            file.as_os_str(),
            "-o".as_ref(),
            exe.as_os_str()
        ])
        .status
        .success()
    );
    assert!(
        bram(&[
            "clean".as_ref(),
            file.as_os_str(),
            "-o".as_ref(),
            exe.as_os_str()
        ])
        .status
        .success()
    );
    assert!(!exe.exists());
}

#[test]
fn recursive_functions() {
    check_equivalence(
        "fn factorial(n: i32) -> i32 { if n == 0 { return 1; } else { return n * factorial(n - 1); } } fn main() -> i32 { return factorial(5); }",
        None,
        120,
        "",
    );
}

#[test]
fn project_commands() {
    let tmp = Temp::new();
    tmp.write("main.atom", "fn main() -> i32 {\nreturn 0;\n}\n");
    fs::create_dir(tmp.0.join("tests")).unwrap();
    tmp.write("tests/basic.atom", "fn test_ok() -> bool { return true; }");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_bram"))
            .current_dir(&tmp.0)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["test"]).status.success());
    assert!(run(&["fmt", "main.atom", "--write"]).status.success());
    assert!(run(&["fmt"]).status.success());
    assert!(run(&["doc"]).status.success());
    tmp.write("library.atom", "pub fn answer() -> i32 { return 42; }");
    assert!(run(&["inspect", "library.atom"]).status.success());
    let inspection = run(&["inspect", "main.atom"]);
    assert!(inspection.status.success());
    assert!(String::from_utf8_lossy(&inspection.stdout).contains("fn main()"));
}

#[test]
fn forwards_program_arguments() {
    let tmp = Temp::new();
    let file = tmp.write(
        "main.atom",
        "import std.args; import std.io; fn main() -> i32 { let mut i = 0; while i < args.count() { io.println(args.get(i)); i += 1; } return 0; }",
    );
    let exe = tmp.0.join("program");
    let direct = bram(&[
        "run".as_ref(),
        file.as_os_str(),
        "--".as_ref(),
        "hello world".as_ref(),
        "-O".as_ref(),
        "".as_ref(),
        "é".as_ref(),
    ]);
    assert!(direct.status.success());
    assert_eq!(direct.stdout, "hello world\n-O\n\né\n".as_bytes());
    assert!(
        bram(&[
            "build".as_ref(),
            file.as_os_str(),
            "-o".as_ref(),
            exe.as_os_str()
        ])
        .status
        .success()
    );
    let native = Command::new(exe)
        .args(["hello world", "-O", "", "é"])
        .output()
        .unwrap();
    assert_eq!(native.status.code(), direct.status.code());
    assert_eq!(native.stdout, direct.stdout);
    assert_eq!(native.stderr, direct.stderr);
}

#[test]
fn argument_bounds_match() {
    check_equivalence(
        "import std.args; fn main() -> i32 { let value = args.get(0); return 0; }",
        None,
        255,
        "",
    );
}

#[test]
fn prints_version_from_version_file() {
    let out = bram(&["version".as_ref()]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("Bram {}", include_str!("../VERSION").trim())
    );
}

#[test]
fn atom_shell_executable() {
    let out = Command::new(env!("CARGO_BIN_EXE_atom"))
        .args(["-c", "import std.io; io.println(\"atom shell\");"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"atom shell\n");
}

#[test]
fn atom_shell_runs_host_commands_and_import_only_snippets() {
    let out = Command::new(env!("CARGO_BIN_EXE_atom"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // Feed a shell command and an import-only Atom line through the REPL.
    let mut child = out;
    use std::io::Write;
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"printf atom-repl\nimport std.io;\n.exit\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("atom-repl"));
    assert!(
        !stdout.contains("unknown local"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn direct_shell_command() {
    let out = bram(&["shell".as_ref(), "printf".as_ref(), "direct-shell".as_ref()]);
    assert!(out.status.success());
    assert_eq!(out.stdout, b"direct-shell");
}

#[test]
fn atom_process_shell() {
    check_equivalence(
        r#"import std.process; fn main() -> i32 { return process.shell("printf atom-shell"); }"#,
        None,
        0,
        "atom-shell",
    );
}
