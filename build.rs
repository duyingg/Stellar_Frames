use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/branding/windows.rc");
    println!("cargo:rerun-if-changed=assets/branding/app.ico");
    println!("cargo:rerun-if-env-changed=RC");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    if !env::var("TARGET").unwrap().contains("windows-msvc") {
        return;
    }

    let compiler = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| {
            let roots = [
                env::var_os("WindowsSdkDir").map(PathBuf::from),
                env::var_os("ProgramFiles(x86)")
                    .map(|p| PathBuf::from(p).join("Windows Kits/10")),
            ];
            for root in roots.into_iter().flatten() {
                let mut versions: Vec<_> = fs::read_dir(root.join("bin"))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|entry| entry.path())
                    .collect();
                versions.sort();
                if let Some(path) = versions.into_iter().rev()
                    .map(|p| p.join("x64/rc.exe"))
                    .find(|p| p.is_file())
                {
                    return Some(path);
                }
            }
            None
        })
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let resource = include_str!("assets/branding/windows.rc")
        .replace("@ICON@", &root.join("assets/branding/app.ico").to_string_lossy().replace('\\', "/"))
        .replace("@VERSION_COMMAS@", &format!("{},0", version.replace('.', ",")))
        .replace("@VERSION@", &version);
    let source = output.join("stellar-frames.rc");
    let compiled = output.join("stellar-frames.res");
    fs::write(&source, resource).expect("write Windows resource file");
    let status = Command::new(compiler)
        .args(["/nologo", "/c65001", "/fo"])
        .arg(&compiled)
        .arg(&source)
        .status()
        .expect("Windows SDK resource compiler is required (set RC to rc.exe)");
    assert!(status.success(), "Windows icon and version resource compilation failed");
    println!("cargo:rustc-link-arg-bin=stellar-frames={}", compiled.display());
}
