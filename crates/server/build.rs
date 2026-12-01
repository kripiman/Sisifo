use std::path::Path;

fn main() {
    let build_dir = Path::new("../../web/build");
    if !build_dir.exists() {
        std::fs::create_dir_all(build_dir).expect("failed to create ../../web/build");
    }
    println!("cargo:rerun-if-changed=../../web/build");
}
