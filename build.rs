use std::{env, path::PathBuf, process::Command};

fn main() {
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    if os != "windows" {
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("desktop.o");
        println!("cargo:rustc-link-arg-bin=Nevisa={}", out.display());
        let mut cc = Command::new("cc");
        cc.args(["-O2", "-c", "-o"]).arg(&out);
        let source = match os.as_str() {
            "linux" => {
                let flags = Command::new("pkg-config").args(["--cflags", "--libs", "gtk+-3.0", "atspi-2", "libpulse-simple"])
                    .output().expect("pkg-config is required");
                assert!(flags.status.success(), "{}", String::from_utf8_lossy(&flags.stderr));
                for flag in String::from_utf8(flags.stdout).unwrap().split_whitespace() {
                    if flag.starts_with("-l") || flag.starts_with("-L") {
                        println!("cargo:rustc-link-arg-bin=Nevisa={flag}");
                    } else { cc.arg(flag); }
                }
                "src/desktop/linux.c"
            }
            "macos" => {
                cc.args(["-fobjc-arc", "-fblocks"]);
                for framework in ["Cocoa","AVFoundation","AudioToolbox","ApplicationServices","CoreFoundation"] {
                    println!("cargo:rustc-link-lib=framework={framework}");
                }
                println!("cargo:rustc-link-lib=objc");
                "src/desktop/macos.m"
            }
            _ => panic!("Unsupported desktop target"),
        };
        println!("cargo:rerun-if-changed={source}");
        println!("cargo:rerun-if-changed=src/desktop/native.h");
        assert!(cc.arg(source).status().expect("C compiler is required").success());
        return;
    }
    for file in ["assets/nevisa.ico", "assets/windows.rc", "assets/windows.manifest"] {
        println!("cargo:rerun-if-changed={file}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let (mut cmd, resource) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let mut rc = Command::new("rc.exe");
        rc.args(["/nologo", "/fo"]);
        (rc, out.join("nevisa.res"))
    } else {
        let mut rc = Command::new("windres");
        rc.args(["-O", "coff", "-o"]);
        (rc, out.join("nevisa.o"))
    };
    assert!(cmd.arg(&resource).arg("assets/windows.rc").status()
        .expect("Windows resource compiler required").success());
    println!("cargo:rustc-link-arg-bin=Nevisa={}", resource.display());
}
