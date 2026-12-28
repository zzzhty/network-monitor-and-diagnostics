use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8(output.stdout).ok()?.trim().to_owned())
}

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let source = "src/macos/events.c";
        println!("cargo:rerun-if-changed={source}");
        cc::Build::new().file(source).compile("nmd_events");
        for framework in ["CoreFoundation", "SystemConfiguration", "IOKit"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=NMD_VALIDATED_REVISION");
    // HEAD covers branch switches/detached commits; the worktree's common
    // packed-refs and loose branch cover commits without a HEAD file change.
    for name in ["HEAD", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            if std::path::Path::new(&path).is_file() {
                println!("cargo:rerun-if-changed={path}");
            }
        }
    }
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        if let Some(path) = git(&["rev-parse", "--git-path", &branch]) {
            let path = std::path::Path::new(&path);
            // A packed branch gets a new loose ref on its next commit. The
            // nearest existing ancestor also covers nested branch names.
            if let Some(watch) = path.ancestors().find(|p| p.exists()) {
                println!("cargo:rerun-if-changed={}", watch.display());
            }
        }
    }
    let revision = git(&["rev-parse", "--verify", "HEAD"]).unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=NMD_BUILD_REVISION={revision}");
}
