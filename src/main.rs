//! Reflected Galaxy: installs (or removes) a mod for the path tracer of Starship v1.0.0, the static
//! recompilation of Super Mario Galaxy 2 for PC (unofficial; not made by Starship's authors).
//!
//! It holds Starship's own source files (GPL-3.0), as v1.0.0 has them and as the patch has them,
//! and nothing of the game's: the game is rebuilt on the player's PC from their own copy, as
//! Starship's setup built it.
//!
//! Usage: run it (double-click) and choose, or
//!   ReflectedGalaxy.exe install|uninstall|status [Starship folder] [--force] [--no-build]

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// (path in the Starship folder, as patched, as Starship v1.0.0 has it: none for a new file)
struct File {
    path: &'static str,
    patched: &'static [u8],
    original: Option<&'static [u8]>,
}

macro_rules! file {
    ($path:literal) => {
        File { path: $path, patched: include_bytes!(concat!("../files/patched/", $path)), original: Some(include_bytes!(concat!("../files/original/", $path))) }
    };
    (new $path:literal) => {
        File { path: $path, patched: include_bytes!(concat!("../files/patched/", $path)), original: None }
    };
}

const FILES: &[File] = &[
    file!("crates/render/shaders/uber.wgsl"),
    file!("crates/render/shaders/uber.spv"),
    file!("crates/render/shaders/pathtrace.wgsl"),
    file!("crates/render/shaders/pathtrace.spv"),
    file!("crates/render/src/trace.rs"),
    file!("crates/render/src/renderer.rs"),
    file!("crates/render/src/lib.rs"),
    file!("crates/render/src/room.rs"),
    file!(new "crates/render/src/reflect_kinds.rs"),
    file!("crates/gx/src/texture.rs"),
    file!("crates/gx/src/frame.rs"),
    file!("crates/settings/src/lib.rs"),
    file!("crates/look/src/settings.rs"),
];

const BACKUP: &str = "reflected-galaxy-backup";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Original,
    Patched,
    Other,
}

fn state(root: &Path, f: &File) -> State {
    let now = std::fs::read(root.join(f.path)).ok();
    match (&now, f.original) {
        (Some(b), _) if b.as_slice() == f.patched => State::Patched,
        (None, None) => State::Original,
        (Some(b), Some(o)) if b.as_slice() == o => State::Original,
        _ => State::Other,
    }
}

fn is_starship(dir: &Path) -> bool {
    dir.join("crates/render/shaders/uber.wgsl").is_file() && dir.join("game/Cargo.toml").is_file()
}

/// The Starship folder: as given, else the one this program is in (or its parent), else
/// %USERPROFILE%\Starship or \FaceShip, else asked for.
fn find_root(given: Option<PathBuf>, interactive: bool) -> Option<PathBuf> {
    if let Some(dir) = given {
        return is_starship(&dir).then_some(dir);
    }
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.to_path_buf());
            if let Some(up) = dir.parent() {
                candidates.push(up.to_path_buf());
            }
        }
    }
    if let Some(home) = std::env::var_os("USERPROFILE") {
        candidates.push(PathBuf::from(&home).join("Starship"));
        candidates.push(PathBuf::from(&home).join("FaceShip"));
    }
    if let Some(found) = candidates.into_iter().find(|d| is_starship(d)) {
        return Some(found);
    }
    if !interactive {
        return None;
    }
    loop {
        let line = ask("Starship folder not found. Paste its path (where Cargo.toml, crates and game are), or leave empty to quit: ");
        let line = line.trim().trim_matches('"');
        if line.is_empty() {
            return None;
        }
        let dir = PathBuf::from(line);
        if is_starship(&dir) {
            return Some(dir);
        }
        println!("  That is not a Starship folder.");
    }
}

fn ask(prompt: &str) -> String {
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().lock().read_line(&mut line);
    line
}

fn running(exe: &str) -> bool {
    Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {exe}"), "/NH"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains(&exe.to_ascii_lowercase()))
        .unwrap_or(false)
}

fn cargo() -> PathBuf {
    if Command::new("cargo").arg("--version").output().is_ok_and(|o| o.status.success()) {
        return PathBuf::from("cargo");
    }
    std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".cargo/bin/cargo.exe")).filter(|p| p.is_file()).unwrap_or_else(|| PathBuf::from("cargo"))
}

/// Rebuilds the game and the launcher with the files now in place.
fn build(root: &Path) -> Result<(), String> {
    let cargo = cargo();
    println!("\nBuilding the game (a minute or two)...");
    let ok = Command::new(&cargo).args(["build", "--release"]).current_dir(root.join("game")).status().map_err(|e| format!("could not run cargo ({e}): is Rust installed? Starship's setup installs it."))?;
    if !ok.success() {
        return Err("the game did not build (see above)".into());
    }
    println!("\nBuilding the launcher...");
    let ok = Command::new(&cargo).args(["build", "--release", "-p", "sb4-launcher"]).current_dir(root).status().map_err(|e| e.to_string())?;
    if !ok.success() {
        return Err("the launcher did not build (see above); the game is done".into());
    }
    Ok(())
}

fn check_closed() -> Result<(), String> {
    for exe in ["sb4-game.exe", "sb4-launcher.exe"] {
        if running(exe) {
            return Err(format!("{exe} is running: close the game and its launcher first"));
        }
    }
    Ok(())
}

fn install(root: &Path, force: bool, no_build: bool) -> Result<(), String> {
    let states: Vec<State> = FILES.iter().map(|f| state(root, f)).collect();
    let others: Vec<&str> = FILES.iter().zip(&states).filter(|(_, s)| **s == State::Other).map(|(f, _)| f.path).collect();
    if !others.is_empty() && !force {
        return Err(format!(
            "these files are neither Starship v1.0.0's nor the mod's (another Starship version, or changed by hand):\n  {}\nNothing was changed. Run with --force to replace them anyway (they are backed up first).",
            others.join("\n  ")
        ));
    }
    if !no_build {
        check_closed()?;
    }
    if states.iter().all(|s| *s == State::Patched) {
        println!("Reflected Galaxy is already installed.");
    } else {
        let backup = root.join(BACKUP);
        for f in FILES {
            let from = root.join(f.path);
            if let Ok(bytes) = std::fs::read(&from) {
                let to = backup.join(f.path);
                std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| e.to_string())?;
                std::fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))?;
            }
        }
        for f in FILES {
            let to = root.join(f.path);
            std::fs::write(&to, f.patched).map_err(|e| format!("{}: {e}", to.display()))?;
        }
        println!("Reflected Galaxy written ({} files; what was there is in {}).", FILES.len(), backup.display());
    }
    if !no_build {
        build(root)?;
    }
    println!("\nDone. Start the game as usual: path tracing on, then Settings > Graphics > Lighting > Reflections.");
    println!("(The first start takes about 30 s longer while the new shaders compile.)");
    Ok(())
}

fn uninstall(root: &Path, force: bool, no_build: bool) -> Result<(), String> {
    if !no_build {
        check_closed()?;
    }
    let mut skipped = Vec::new();
    let mut changed = 0;
    for f in FILES {
        let path = root.join(f.path);
        match state(root, f) {
            State::Original => {}
            State::Other if !force => skipped.push(f.path),
            _ => {
                match f.original {
                    Some(o) => std::fs::write(&path, o).map_err(|e| format!("{}: {e}", path.display()))?,
                    None => {
                        let _ = std::fs::remove_file(&path);
                    }
                }
                changed += 1;
            }
        }
    }
    if !skipped.is_empty() {
        println!("Left alone (neither the mod's nor v1.0.0's; --force puts v1.0.0's back):\n  {}", skipped.join("\n  "));
    }
    if changed == 0 {
        println!("Starship's own files are already in place.");
    } else {
        println!("Starship v1.0.0's files put back ({changed}).");
    }
    if !no_build {
        build(root)?;
    }
    println!("\nDone: Starship is back to its own path tracer.");
    Ok(())
}

fn status(root: &Path) {
    let states: Vec<State> = FILES.iter().map(|f| state(root, f)).collect();
    let summary = if states.iter().all(|s| *s == State::Patched) {
        "installed"
    } else if states.iter().all(|s| *s == State::Original) {
        "not installed (Starship v1.0.0)"
    } else {
        "mixed or another version"
    };
    println!("Starship folder: {}\nReflected Galaxy: {summary}", root.display());
    for (f, s) in FILES.iter().zip(&states) {
        if *s == State::Other {
            println!("  other: {}", f.path);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let force = args.iter().any(|a| a == "--force");
    let no_build = args.iter().any(|a| a == "--no-build");
    let plain: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let interactive = plain.is_empty();
    println!("Reflected Galaxy v{} - a mod for Starship v1.0.0 (Super Mario Galaxy 2 for PC)", env!("CARGO_PKG_VERSION"));
    println!("Unofficial: not made by Starship's authors. Starship is theirs, licensed GPL-3.0.");
    println!("Traced reflections and refraction, with per-kind Reflections settings. Holds no game files.\n");
    let action = plain.first().map(|s| s.to_ascii_lowercase());
    let root = find_root(plain.get(1).map(PathBuf::from), interactive);
    let Some(root) = root else {
        eprintln!("No Starship folder found. Run it from inside the Starship folder, or pass the folder: ReflectedGalaxy.exe install C:\\path\\to\\Starship");
        if interactive {
            ask("\nPress Enter to close.");
        }
        std::process::exit(1);
    };
    let result = match action.as_deref() {
        Some("install") => install(&root, force, no_build),
        Some("uninstall") => uninstall(&root, force, no_build),
        Some("status") => {
            status(&root);
            Ok(())
        }
        Some(other) => Err(format!("unknown command {other}: use install, uninstall or status")),
        None => {
            status(&root);
            match ask("\n[1] Install  [2] Uninstall  [3] Quit\nChoose: ").trim() {
                "1" => install(&root, force, no_build),
                "2" => uninstall(&root, force, no_build),
                _ => Ok(()),
            }
        }
    };
    let code = match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("\nError: {e}");
            1
        }
    };
    if interactive {
        ask("\nPress Enter to close.");
    }
    std::process::exit(code);
}
