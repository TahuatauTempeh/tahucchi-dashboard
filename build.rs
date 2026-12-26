// allow camelCase function names and lowercase constants to match project style
#![allow(non_snake_case, non_upper_case_globals)]

// build script entrypoint

// imports for environment lookup, file writes, paths, and spawning rc.exe
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// fn main()
// └── runs before cargo compiles the app and embeds the windows icon when targeting windows
fn main() {
    // tell cargo to re-run this script if the icon file changes
    println!("cargo:rerun-if-changed=assets/app_icon.ico");

    // also re-run if the injected release version env variable changes
    println!("cargo:rerun-if-env-changed=TAHU_RELEASE_VERSION");

    // only run the windows resource compiler when building for windows
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // embed assets/app_icon.ico directly into the executable
        embedWindowsIcon();
    }
}

// windows icon embedding

// fn embedWindowsIcon()
// └── writes a tiny .rc script, compiles it with rc.exe, and links it into the windows binary
// └── skips gracefully with a warning if rc.exe is not available
fn embedWindowsIcon() {
    // try locating rc.exe on this machine first
    let Some(resource_compiler_path) = findResourceCompilerExecutable() else {
        // warn instead of failing the build if the sdk tool is missing
        println!("cargo:warning=rc.exe not found; skipping Windows .exe icon embedding");
        return;
    };

    // grab the project root directory from cargo
    let Ok(manifest_directory) = env::var("CARGO_MANIFEST_DIR") else {
        return;
    };

    // grab cargo's temporary build output directory
    let Ok(output_directory) = env::var("OUT_DIR") else {
        return;
    };

    // build the full path to the windows icon file
    let icon_path = Path::new(&manifest_directory)
        .join("assets")
        .join("app_icon.ico");

    // bail out quietly with a warning if the icon file is missing
    if !icon_path.is_file() {
        println!("cargo:warning=assets/app_icon.ico missing; skipping Windows icon");
        return;
    }

    // prepare output paths for the generated .rc script and compiled .res binary
    let output_path_buf = PathBuf::from(output_directory);
    let resource_script_path = output_path_buf.join("app_icon.rc");
    let resource_binary_path = output_path_buf.join("app_icon.res");

    // replace backslashes with forward slashes so rc.exe does not parse them as escapes
    let escaped_icon_path = icon_path.to_string_lossy().replace('\\', "/");

    // write the single line that assigns our icon file to resource id 1
    let resource_script_contents = format!("1 ICON \"{escaped_icon_path}\"\n");

    // stop early if writing the temporary .rc file fails
    if fs::write(&resource_script_path, resource_script_contents).is_err() {
        return;
    }

    // invoke rc.exe silently to compile the .rc file into a .res file
    let compiler_status = Command::new(resource_compiler_path)
        .arg("/nologo")
        .arg("/fo")
        .arg(&resource_binary_path)
        .arg(&resource_script_path)
        .status();

    // attach the compiled resource to the binary when rc.exe succeeds
    if matches!(compiler_status, Ok(exit_status) if exit_status.success())
        && resource_binary_path.is_file()
    {
        // pass the .res file to the linker
        println!(
            "cargo:rustc-link-arg-bins={}",
            resource_binary_path.display()
        );
    } else {
        // warn rather than breaking the build on linker mismatch
        println!("cargo:warning=rc.exe failed; skipping Windows .exe icon embedding");
    }
}

// fn findResourceCompilerExecutable() -> Option<PathBuf>
// └── searches path first, then scans the newest installed windows 10/11 sdk directory
fn findResourceCompilerExecutable() -> Option<PathBuf> {
    // check every directory listed in the path environment variable
    if let Some(path_environment) = env::var_os("PATH") {
        // split path using os-appropriate separator
        for directory in env::split_paths(&path_environment) {
            // build the candidate executable path inside this folder
            let candidate_path = directory.join("rc.exe");

            // return immediately when found
            if candidate_path.is_file() {
                return Some(candidate_path);
            }
        }
    }

    // fall back to the default windows kits sdk folder
    let windows_kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");

    // read the version subdirectories inside windows kits
    let directory_entries = fs::read_dir(windows_kits_bin).ok()?;

    // collect only subdirectory paths representing sdk versions
    let mut sdk_versions: Vec<PathBuf> = directory_entries
        .filter_map(|entry| entry.ok().map(|item| item.path()))
        .filter(|path| path.is_dir())
        .collect();

    // sort descending so we pick the newest sdk version first
    sdk_versions.sort();
    sdk_versions.reverse();

    // check each version folder across supported cpu architectures
    for version_directory in sdk_versions {
        for architecture in ["x64", "x86", "arm64"] {
            // construct the expected path to rc.exe
            let candidate_path = version_directory.join(architecture).join("rc.exe");

            // return the first rc.exe that exists on disk
            if candidate_path.is_file() {
                return Some(candidate_path);
            }
        }
    }

    // no rc.exe found on this machine
    None
}
