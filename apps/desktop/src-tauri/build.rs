#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a build script reports failure by aborting the build"
)]

use std::{env, path::PathBuf, process::Command};

fn main() {
    // Only the Swift source is an input. The compiled helper in binaries/ is this script's output;
    // listing it too made every build rewrite it and rerun the script, and `tauri dev` restarted
    // on each rewrite in an endless loop. A deleted helper comes back with `cargo clean`.
    println!("cargo:rerun-if-changed=apple/ConversationModel.swift");
    println!("cargo:rerun-if-changed=apple/WordTranslation.swift");
    println!("cargo:rerun-if-changed=apple/WidgetReload.swift");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let target = env::var("TARGET").expect("Cargo provides target");
        let architecture = target.split('-').next().expect("target architecture");
        let architecture = if architecture == "aarch64" {
            "arm64"
        } else {
            architecture
        };
        compile_helper(
            architecture,
            "apple/ConversationModel.swift",
            "apple-conversation",
            false,
        );
        compile_helper(
            architecture,
            "apple/WordTranslation.swift",
            "apple-translation",
            true,
        );
        link_widget_reload(architecture);
    }
    println!("cargo:rerun-if-changed=voice/Speech.cpp");
    println!("cargo:rerun-if-changed=voice/licenses");
    println!("cargo:rerun-if-changed=../scripts/prepare-voice.sh");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64")
    {
        let status = Command::new("sh")
            .arg("../scripts/prepare-voice.sh")
            .status()
            .expect("Could not prepare bundled local voice");
        assert!(status.success(), "Could not prepare bundled local voice");
    }
    tauri_build::build()
}

fn compile_helper(architecture: &str, source: &str, binary: &str, is_library: bool) {
    let output = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("binaries")
        .join(binary);
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    let cache = PathBuf::from(env::var("OUT_DIR").unwrap()).join("swift-cache");
    let mut compiler = Command::new("xcrun");
    compiler.args([
        "swiftc",
        "-O",
        "-target",
        &format!("{architecture}-apple-macosx14.0"),
    ]);
    if is_library {
        compiler.arg("-parse-as-library");
    }
    let status = compiler
        .arg(source)
        .arg("-o")
        .arg(&output)
        .arg("-module-cache-path")
        .arg(cache)
        .status()
        .expect("Swift compiler is required for bundled Apple helpers");
    assert!(status.success(), "Could not compile {binary}");
    let status = Command::new("codesign")
        .args(["--force", "--sign", "-"])
        .arg(&output)
        .status()
        .expect("codesign is required for bundled Apple helpers");
    assert!(status.success(), "Could not sign {binary}");
}

fn link_widget_reload(architecture: &str) {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let status = Command::new("xcrun")
        .args([
            "swiftc",
            "-O",
            "-parse-as-library",
            "-emit-library",
            "-static",
            "-target",
            &format!("{architecture}-apple-macosx14.0"),
            "-module-name",
            "WidgetReload",
            "apple/WidgetReload.swift",
            "-module-cache-path",
        ])
        .arg(out.join("swift-cache"))
        .arg("-o")
        .arg(out.join("libwidgetreload.a"))
        .status()
        .expect("Swift compiler is required for the widget reload hook");
    assert!(status.success(), "Could not compile the widget reload hook");
    let sdk = Command::new("xcrun")
        .arg("--show-sdk-path")
        .output()
        .expect("xcrun knows the macOS SDK");
    let sdk = String::from_utf8(sdk.stdout).unwrap();
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=widgetreload");
    println!("cargo:rustc-link-lib=framework=WidgetKit");
    println!(
        "cargo:rustc-link-search=native={}/usr/lib/swift",
        sdk.trim()
    );
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
}
