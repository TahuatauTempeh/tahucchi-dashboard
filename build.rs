// --- FILE PURPOSE ---
// Cargo build script that runs before compiling the app.
// On Windows builds, it embeds assets/app_icon.ico into the final .exe file.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/* ---------- BUILD SCRIPT ---------- */

// main()
// └── runs before cargo compiles the app
// └── on windows it embeds assets/app_icon.ico right into the .exe
fn main() {
    // tell cargo to re-run this script if the icon file changes
    println!("cargo:rerun-if-changed=assets/app_icon.ico");
    // also re-run if the release version env var changes
    println!("cargo:rerun-if-env-changed=TAHU_RELEASE_VERSION");

    // check if we are building for windows before running rc.exe
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // embed the windows .ico resource into the binary
        embed_windows_icon();
    }
}

/* ---------- WINDOWS ICON ---------- */

// embed_windows_icon()
// └── writes a tiny .rc script, compiles it with rc.exe, and links it into the exe
// └── careful: skips gracefully with a warning if rc.exe isn't installed
fn embed_windows_icon() {
    // try to locate rc.exe on this machine
    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found; skipping Windows .exe icon embedding");
        return;
    };

    // grab the project root directory from cargo
    let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    // grab cargo's temp build output folder
    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };

    // build the full path to assets/app_icon.ico and make sure it exists
    let ico_path = Path::new(&manifest_dir).join("assets").join("app_icon.ico");
    if !ico_path.is_file() {
        println!("cargo:warning=assets/app_icon.ico missing; skipping Windows icon");
        return;
    }

    // set up output paths for the generated .rc script and compiled .res file
    let out_path = PathBuf::from(out_dir);
    let rc_path = out_path.join("app_icon.rc");
    let res_path = out_path.join("app_icon.res");

    // swap backslashes for forward slashes so rc.exe doesn't treat them as escapes
    let escaped_ico = ico_path.to_string_lossy().replace('\\', "/");
    // this one line tells windows to use our file as icon id 1
    let rc_contents = format!("1 ICON \"{escaped_ico}\"\n");
    if fs::write(&rc_path, rc_contents).is_err() {
        return;
    }

    // run rc.exe quietly to turn app_icon.rc into app_icon.res
    let status = Command::new(rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .status();

    // if rc.exe worked and created the file, tell the linker to attach it
    if matches!(status, Ok(s) if s.success()) && res_path.is_file() {
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    } else {
        println!("cargo:warning=rc.exe failed; skipping Windows .exe icon embedding");
    }
}

// find_rc_exe() -> Option<PathBuf>
// └── looks for rc.exe in PATH first, then checks the newest Windows SDK folder
fn find_rc_exe() -> Option<PathBuf> {
    // check every folder in PATH first
    if let Some(path_env) = env::var_os("PATH") {
        for dir in env::split_paths(&path_env) {
            let candidate = dir.join("rc.exe");
            // return the first match we find
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // fallback: look inside the standard windows kits folder
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = fs::read_dir(kits_bin).ok()?;
    // collect all version subfolders
    let mut versions: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|item| item.path()))
        .filter(|p| p.is_dir())
        .collect();
    // sort and reverse so we try the newest sdk version first
    versions.sort();
    versions.reverse();

    // walk each sdk version and check the cpu arch subfolders
    for ver_dir in versions {
        for arch in ["x64", "x86", "arm64"] {
            let candidate = ver_dir.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // nothing found anywhere
    None
}
