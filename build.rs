use std::process::Command;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();

        let rc = format!("{manifest}/assets/icon.rc");
        let res = format!("{manifest}/target/icon.res");

        let status = Command::new("x86_64-w64-mingw32-windres")
            .args(["-i", &rc, "-O", "coff", "-o", &res])
            .status()
            .expect("Nie można uruchomić windres");

        assert!(status.success(), "windres zakończył się błędem");

        println!("cargo:rustc-link-arg={res}");
        println!("cargo:rerun-if-changed={rc}");
        println!("cargo:rerun-if-changed={manifest}/assets/icon.ico");
    }
}
