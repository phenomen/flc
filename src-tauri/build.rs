use std::path::Path;
use std::{env, fs, io};

fn main() {
    tauri_build::build();
    link_cef_runtime_files();
}

/// Linux + CEF only: puts the CEF runtime files (`libcef.so`, its `.pak`/`.bin`/`.dat` resources
/// and `locales/`) next to the unbundled executable, so `tauri dev` and `cargo run` can start.
///
/// `cef-dll-sys` is meant to do this itself, but it finds the target directory by going three
/// levels up from its `OUT_DIR`. Cargo's build-dir layout (the default since Rust 1.100) nests
/// `OUT_DIR` one level deeper, so the files end up in `target/<profile>/build/` instead, and the
/// binary fails with "libcef.so: cannot open shared object file". Bundles are unaffected: the
/// bundler takes the files straight from the CEF distribution.
///
/// Cargo runs this script after the `cef-dll-sys` and `tauri-runtime-cef` ones (they declare
/// `links`), which is also how the distribution path reaches us. Files are hard-linked, as
/// `libcef.so` alone is over a gigabyte.
fn link_cef_runtime_files() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    println!("cargo:rerun-if-env-changed=DEP_TAURI_RUNTIME_CEF_CEF_DIR");
    let Ok(cef_dir) = env::var("DEP_TAURI_RUNTIME_CEF_CEF_DIR") else {
        return;
    };
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is set for build scripts");

    // The profile directory (where the executable is written) holds Cargo's `build` directory,
    // whichever of the two layouts is in use.
    let Some(profile_dir) = Path::new(&out_dir)
        .ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent)
    else {
        println!("cargo:warning=could not locate the target profile directory from {out_dir}");
        return;
    };

    let cef_dir = Path::new(&cef_dir);
    stub_missing_angle_libraries(cef_dir);

    let result = link_files(cef_dir, profile_dir)
        .and_then(|()| link_files(&cef_dir.join("locales"), &profile_dir.join("locales")));
    if let Err(error) = result {
        println!(
            "cargo:warning=failed to place the CEF runtime files in {}: {error}",
            profile_dir.display()
        );
    }
}

/// Workaround for the AppImage bundler in Tauri CLI 3.0.0-alpha.6, which copies a fixed list of CEF
/// files that still names ANGLE's `libEGL.so` and `libGLESv2.so`. CEF 154's Linux distribution no
/// longer ships them, so bundling fails with "Failed to copy cef file libEGL.so".
///
/// An empty placeholder isn't an ELF, so the bundler doesn't hand it to quick-sharun, and Chromium
/// fails to load it the same way it fails to load a missing file. Remove this once the bundler
/// stops requiring them.
fn stub_missing_angle_libraries(cef_dir: &Path) {
    for name in ["libEGL.so", "libGLESv2.so"] {
        let path = cef_dir.join(name);
        // Reruns whenever the placeholder is gone, like on a CI runner with a fresh CEF download
        // but a cached target directory.
        println!("cargo:rerun-if-changed={}", path.display());
        if path.exists() {
            continue;
        }
        if let Err(error) = fs::File::create(&path) {
            println!(
                "cargo:warning=failed to create a placeholder {}: {error}",
                path.display()
            );
        }
    }
}

/// Hard-links (or, across filesystems, copies) every file directly inside `src` into `dest`,
/// skipping files that are already in place.
fn link_files(src: &Path, dest: &Path) -> io::Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let source = entry.metadata()?;
        if !source.is_file() {
            continue;
        }
        let target = dest.join(entry.file_name());
        if let Ok(existing) = fs::metadata(&target) {
            if existing.len() == source.len() {
                continue;
            }
            fs::remove_file(&target)?;
        }
        if fs::hard_link(entry.path(), &target).is_err() {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
