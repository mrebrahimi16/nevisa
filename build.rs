use std::{env, path::PathBuf, process::Command};

fn main() {
    if env::var_os("CARGO_FEATURE_WINDOWS_APP").is_none() {
        return;
    }
    for file in ["assets/deskdict.ico", "assets/windows.rc", "assets/windows.manifest"] {
        println!("cargo:rerun-if-changed={file}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let (mut cmd, resource) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let mut rc = Command::new("rc.exe");
        rc.args(["/nologo", "/fo"]);
        (rc, out.join("deskdict.res"))
    } else {
        let mut rc = Command::new("windres");
        rc.args(["-O", "coff", "-o"]);
        (rc, out.join("deskdict.o"))
    };
    assert!(cmd.arg(&resource).arg("assets/windows.rc").status()
        .expect("Windows resource compiler required").success());
    println!("cargo:rustc-link-arg-bin=DeskDict={}", resource.display());
}
