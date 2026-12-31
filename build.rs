use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/SSS.ico");
    println!("cargo:rerun-if-changed=SSS.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let rc_file = out.join("sss.res");
    let obj = out.join("sss.obj");
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join(r"Windows Kits\10\bin");
    let rc = fs::read_dir(sdk)
        .unwrap()
        .flatten()
        .map(|e| e.path().join(r"x64\rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .expect("Windows SDK rc.exe");
    let cvt = PathBuf::from(env::var_os("WINDIR").unwrap())
        .join(r"Microsoft.NET\Framework64\v4.0.30319\cvtres.exe");
    assert!(Command::new(rc)
        .args(["/nologo", "/fo"])
        .arg(&rc_file)
        .arg("SSS.rc")
        .status()
        .unwrap()
        .success());
    assert!(Command::new(cvt)
        .args(["/NOLOGO", "/MACHINE:X64"])
        .arg(format!("/OUT:{}", obj.display()))
        .arg(rc_file)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg={}", obj.display());
}
