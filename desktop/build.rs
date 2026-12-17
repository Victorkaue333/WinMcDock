//! Embeds the icon and the application manifest into `windock.exe` on Windows.
//! Uses the MinGW `windres` directly (no extra crate); override with `WINDRES`.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let res_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default())
        .join("assets")
        .join("windows");
    for file in ["windock.rc", "windock.manifest", "../brand/windock.ico"] {
        println!("cargo:rerun-if-changed={}", res_dir.join(file).display());
    }
    println!("cargo:rerun-if-env-changed=WINDRES");

    // The Control Center UI is compiled for every target, before the Windows-only resources.
    println!("cargo:rerun-if-changed=ui");
    let ui_config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_bundled_translations("ui/translations")
        .with_default_translation_context(slint_build::DefaultTranslationContext::None)
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    if let Err(e) = slint_build::compile_with_config("ui/app.slint", ui_config) {
        panic!("could not compile ui/app.slint: {e}");
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        println!("cargo:warning=resources are only embedded with the GNU toolchain (windres)");
        return;
    }

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default()).join("windock-res.o");
    let windres = env::var("WINDRES").unwrap_or_else(|_| "windres".into());
    // Relative input + current_dir: windres hands the input path to the C preprocessor
    // through a shell, which breaks on paths with spaces.
    let status = Command::new(&windres)
        .current_dir(&res_dir)
        .args([
            "--input-format=rc",
            "--output-format=coff",
            "--input=windock.rc",
        ])
        .arg(format!("--output={}", out.display()))
        .status();
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => panic!("{windres} failed ({s}) compiling assets/windows/windock.rc"),
        Err(e) => panic!("could not run {windres} (MinGW must be on PATH): {e}"),
    }
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
