// --- FILE PURPOSE ---
// Cargo build script that runs before compiling the app.
// On Windows builds, it embeds assets/app_icon.ico into the final .exe file.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// --- BUILD SCRIPT (WINDOWS EXE ICON) ---
fn main() {
    // Re-run this script whenever the icon file or release version changes
    println!("cargo:rerun-if-changed=assets/app_icon.ico");
    println!("cargo:rerun-if-env-changed=TAHU_RELEASE_VERSION");

    // Only run the Windows icon embedder when targeting Windows
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_icon();
    }
}

/// Compiles `assets/app_icon.ico` into a `.res` resource and links it into the Windows binary.
fn embed_windows_icon() {
    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found; skipping Windows .exe icon embedding");
        return;
    };

    let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };

    let ico_path = Path::new(&manifest_dir).join("assets").join("app_icon.ico");
    if !ico_path.is_file() {
        println!("cargo:warning=assets/app_icon.ico missing; skipping Windows icon");
        return;
    }

    // Write a tiny .rc file pointing at our icon and compile it to .res with rc.exe
    let out_path = PathBuf::from(out_dir);
    let rc_path = out_path.join("app_icon.rc");
    let res_path = out_path.join("app_icon.res");

    // rc.exe prefers forward slashes inside quoted paths
    let escaped_ico = ico_path.to_string_lossy().replace('\\', "/");
    let rc_contents = format!("1 ICON \"{escaped_ico}\"\n");
    if fs::write(&rc_path, rc_contents).is_err() {
        return;
    }

    // Run rc.exe silently to produce the compiled icon resource
    let status = Command::new(rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .status();

    // Tell the linker to attach the compiled resource to the binary
    if matches!(status, Ok(s) if s.success()) && res_path.is_file() {
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    } else {
        println!("cargo:warning=rc.exe failed; skipping Windows .exe icon embedding");
    }
}

/// Finds `rc.exe` on `PATH` or under the standard Windows 10/11 SDK installation tree.
fn find_rc_exe() -> Option<PathBuf> {
    // 1. Check PATH first in case the developer shell already exposes rc.exe
    if let Some(path_env) = env::var_os("PATH") {
        for dir in env::split_paths(&path_env) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // 2. Otherwise search the newest installed Windows SDK folder
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = fs::read_dir(kits_bin).ok()?;
    let mut versions: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|item| item.path()))
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.reverse();

    for ver_dir in versions {
        for arch in ["x64", "x86", "arm64"] {
            let candidate = ver_dir.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}
