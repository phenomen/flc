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
    let result = link_files(cef_dir, profile_dir)
        .and_then(|()| link_files(&cef_dir.join("locales"), &profile_dir.join("locales")));
    if let Err(error) = result {
        println!(
            "cargo:warning=failed to place the CEF runtime files in {}: {error}",
            profile_dir.display()
        );
    }
}

/// Hard-links (or, across filesystems, copies) every file directly inside `src` into `dest`,
/// skipping files that are already in place.
fn link_files(src: &Path, dest: &Path) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;

    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let source = entry.metadata()?;
        if !source.is_file() {
            continue;
        }
        let target = dest.join(entry.file_name());
        if let Ok(existing) = fs::metadata(&target) {
            let same_file = existing.dev() == source.dev() && existing.ino() == source.ino();
            if same_file || existing.len() == source.len() {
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
