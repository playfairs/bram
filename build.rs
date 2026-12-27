use std::{env, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap();
    println!("cargo:rustc-env=BRAM_HOST_TARGET={target}");
    let version_path = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("VERSION");
    let version = std::fs::read_to_string(&version_path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", version_path.display()));
    let version = version.trim();
    assert!(
        !version.is_empty() && !version.bytes().any(|byte| byte.is_ascii_whitespace()),
        "VERSION must contain a non-empty version without whitespace"
    );
    println!("cargo:rustc-env=BRAM_VERSION={version}");
    println!("cargo:rerun-if-changed=VERSION");
    let rustc = env::var_os("RUSTC").unwrap();
    for (name, source, kind, file) in [
        (
            "atr",
            "vendor/atom-atr-2.1.0/src/lib.rs",
            "rlib",
            "libatr.rlib",
        ),
        (
            "atr",
            "vendor/atom-atr-2.1.0/src/lib.rs",
            "staticlib",
            "libatr.a",
        ),
        (
            "atom_std",
            "vendor/atom-std-2.1.0/src/lib.rs",
            "staticlib",
            "libatom_std.a",
        ),
    ] {
        let mut cmd = Command::new(&rustc);
        cmd.current_dir(env::var_os("CARGO_MANIFEST_DIR").unwrap());
        cmd.args([
            "--edition=2024",
            "--crate-name",
            name,
            "--crate-type",
            kind,
            "--target",
            &target,
            source,
            "-o",
        ])
        .arg(out.join(file));
        if name == "atom_std" {
            cmd.arg("--extern")
                .arg(format!("atr={}", out.join("libatr.rlib").display()));
        }
        assert!(cmd.status().unwrap().success());
    }
    println!("cargo:rerun-if-changed=vendor/atom-atr-2.1.0/src/lib.rs");
    println!("cargo:rerun-if-changed=vendor/atom-std-2.1.0/src/lib.rs");
}
