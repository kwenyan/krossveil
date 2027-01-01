use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.res");
    println!("cargo:rerun-if-changed=assets/krossveil_icon.ico");
    let res = Path::new("assets/app.res");
    if res.exists() {
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
