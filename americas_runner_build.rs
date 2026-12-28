use std::path::PathBuf;
use std::process::Command;

fn main() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for path in [
        "engine/Cargo.toml",
        "engine/Cargo.lock",
        "engine/rust-toolchain.toml",
        "engine/apps",
        "engine/crates",
        "engine/shaders",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }

    // America's Launcher already selected the stable toolchain for its outer
    // `cargo +stable ...` command. CARGO here may be the real cargo.exe, which
    // does not accept rustup's `+toolchain` selector.
    let cargo = std::env::var_os("CARGO").map(PathBuf::from).unwrap_or_else(|| "cargo".into());
    let target = repo.join("target").join("americas-engine");
    let status = Command::new(cargo)
        .arg("build")
        .arg("--release")
        .arg("--locked")
        .arg("--target")
        .arg("x86_64-pc-windows-msvc")
        .arg("--package")
        .arg("suspect")
        .arg("--manifest-path")
        .arg(repo.join("engine").join("Cargo.toml"))
        .current_dir(&repo)
        .env("CARGO_TARGET_DIR", &target)
        .status()
        .expect("start the locked Suspect engine build for the Americas Launcher runner");

    if !status.success() {
        panic!("the Suspect engine build for the Americas Launcher runner failed ({status})");
    }

    let exe = target
        .join("x86_64-pc-windows-msvc")
        .join("release")
        .join("victory-suspect.exe");
    assert!(exe.is_file(), "the engine build completed without producing {}", exe.display());
}
