use std::path::PathBuf;
use std::process::Command;

fn main() {
    let result = runner_path().and_then(|runner| {
        Command::new(&runner)
            .args(std::env::args_os().skip(1))
            .status()
            .map_err(|error| format!("could not start {}: {error}", runner.display()))
    });

    match result {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("Americas Launcher runner error: {error}");
            std::process::exit(1);
        }
    }
}

fn runner_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|error| format!("cannot locate victory.exe: {error}"))?;
    let target = exe
        .parent()
        .and_then(|release| release.parent())
        .ok_or_else(|| format!("unexpected runner path: {}", exe.display()))?;
    Ok(target
        .join("americas-engine")
        .join("x86_64-pc-windows-msvc")
        .join("release")
        .join("victory-suspect.exe"))
}
