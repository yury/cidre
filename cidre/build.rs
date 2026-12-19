use std::{env, path::PathBuf, process::Command};

fn has_feature(name: &str) -> bool {
    env::var_os(format!("CARGO_FEATURE_{}", name.to_uppercase())).is_some()
}

fn sdk_root(sdk: &str) -> Option<PathBuf> {
    let sdk = if sdk == "maccatalyst" { "macosx" } else { sdk };
    let output = Command::new("xcrun")
        .arg("--sdk")
        .arg(sdk)
        .arg("--show-sdk-path")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let output = String::from_utf8(output.stdout).ok()?;
    Some(PathBuf::from(output.trim()))
}

// Weak references require a symbol in the link SDK even when the runtime
// class may be absent. Use runtime lookup with older or unidentified SDKs.
fn supports_weak_classes(root: &std::path::Path) -> bool {
    let path = root.join("SDKSettings.json");
    let Ok(settings) = std::fs::read_to_string(&path) else {
        return false;
    };
    println!("cargo:rerun-if-changed={}", path.display());
    let Some((_, rest)) = settings.split_once("\"Version\"") else {
        return false;
    };
    let Some(version) = rest.split('"').nth(1) else {
        return false;
    };
    let mut parts = version.split('.').map(|v| v.parse::<u32>().unwrap_or(0));
    // AVCaptureDeviceDirectionCoordinator is the newest import (iOS 27.1).
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0)) >= (27, 1)
}

fn clang_link_search_path() -> String {
    let compiler = env::var("CC").unwrap_or_else(|_| "clang".into());
    let output = Command::new(&compiler)
        .arg("--print-search-dirs")
        .output()
        .unwrap();
    if !output.status.success() {
        panic!("Can't get search paths from {compiler}");
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some((a, b)) = line.split_once('=') {
            if a == "libraries: " {
                return format!("{}/lib/darwin", b);
            }
        }
    }
    panic!("{compiler} is missing search paths");
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(cidre_weak_imports)");
    if env::var_os("DOCS_RS").is_some() {
        return;
    }

    println!("cargo:rerun-if-changed=build.rs");
    for name in ["CC", "SDKROOT", "DEVELOPER_DIR"] {
        println!("cargo:rerun-if-env-changed={name}");
    }

    let sdk = match env::var("TARGET").unwrap().as_ref() {
        "aarch64-apple-darwin" | "x86_64-apple-darwin" => "macosx",
        "aarch64-apple-ios" => "iphoneos",
        "x86_64-apple-ios" | "aarch64-apple-ios-sim" => "iphonesimulator",
        "aarch64-apple-ios-macabi" => "maccatalyst",
        "aarch64-apple-tvos" => "appletvos",
        "aarch64-apple-tvos-sim" => "appletvsimulator",
        "arm64_32-apple-watchos" => "watchos",
        "aarch64-apple-watchos" => "watchos",
        "aarch64-apple-watchos-sim" => "watchsimulator",
        "aarch64-apple-visionos" => "xros",
        "aarch64-apple-visionos-sim" => "xrsimulator",
        x => panic!("unknown triple: {x}"),
    };

    let clang_rt = match sdk {
        "macosx" | "maccatalyst" => "clang_rt.osx",
        "iphoneos" => "clang_rt.ios",
        "iphonesimulator" => "clang_rt.iossim",
        "appletvos" => "clang_rt.tvos",
        "appletvsimulator" => "clang_rt.tvossim",
        "watchos" => "clang_rt.watchos",
        "watchsimulator" => "clang_rt.watchossim",
        "xros" => "clang_rt.xros",
        "xrsimulator" => "clang_rt.xrossim",
        x => panic!("unknown sdk {x}"),
    };

    println!("cargo:rustc-link-lib={}", clang_rt);
    println!("cargo:rustc-link-search={}", clang_link_search_path());

    if has_feature("swift") {
        println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
    }

    let root = || {
        env::var_os("SDKROOT")
            .map(PathBuf::from)
            .or_else(|| sdk_root(sdk))
    };
    // Simulator, watch and Catalyst SDKs omit some device classes.
    if matches!(sdk, "macosx" | "iphoneos" | "appletvos" | "xros")
        && has_feature("ns")
        && root().as_deref().is_some_and(supports_weak_classes)
    {
        println!("cargo:rustc-cfg=cidre_weak_imports");
    }
    if sdk == "maccatalyst" {
        let sdkroot = root().expect("Mac Catalyst requires a macOS SDK");
        println!(
            "cargo:rustc-link-search=system={}/System/iOSSupport/usr",
            sdkroot.display()
        );
        println!(
            "cargo:rustc-link-search=framework={}/System/iOSSupport/System/Library/Frameworks",
            sdkroot.display()
        );
    }

    if (sdk == "macosx" || sdk == "maccatalyst") && has_feature("private") {
        println!("cargo:rustc-link-search=framework=/System/Library/PrivateFrameworks");
        println!(
            "cargo:rustc-link-search=framework=/Library/Apple/System/Library/PrivateFrameworks"
        );
    }
}
