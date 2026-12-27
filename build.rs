fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=QMode.ico");
    let obj = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("app.res");
    let mut cmd = if std::env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let mut c = std::process::Command::new("rc.exe");
        c.arg("/fo").arg(&obj).arg("app.rc");
        c
    } else {
        let mut c =
            std::process::Command::new(std::env::var("WINDRES").unwrap_or("windres".into()));
        c.args(["-i", "app.rc", "-O", "coff", "-o"]).arg(&obj);
        c
    };
    if cmd.status().is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg={}", obj.display())
    } else {
        println!("cargo:warning=Resource compiler unavailable, using default window icon");
    }
}
