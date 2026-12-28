use std::path::PathBuf;
use std::process::Command;

fn main() {
    let result = runner_path().and_then(|runner| {
        let mut args: Vec<_> = std::env::args_os().skip(1).collect();
        if !args.iter().any(|arg| {
            arg == std::ffi::OsStr::new("--card-budget")
                || arg.to_string_lossy().starts_with("--card-budget=")
        }) {
            // Keep about 1 GiB of the A750's reported 7 GiB budget available
            // to Windows and other GPU users before the engine starts evicting.
            args.extend(["--card-budget".into(), "6144".into()]);
        }

        Command::new(&runner)
            .args(args)
            // Parallel BLAS/TLAS batches and deferred RT barriers are the
            // risky path implicated by the A750 driver's compute-dispatch AV.
            // Preserve an explicit environment choice from the user/launcher.
            .env(
                "SUSPECT_RT_PARALLEL_BLAS",
                std::env::var_os("SUSPECT_RT_PARALLEL_BLAS").unwrap_or_else(|| "0".into()),
            )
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
