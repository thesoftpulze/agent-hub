use std::path::Path;

const PLACEHOLDER: &str = "<!doctype html><title>Agent Hub</title><p>The UI is not built. Run: pnpm --dir frontend build\n";

/// Lets the Rust code build before the frontend does.
fn main() {
    let dist = Path::new("../../frontend/dist");
    let index = dist.join("index.html");
    if !index.exists() {
        std::fs::create_dir_all(dist).expect("frontend/dist can be created");
        std::fs::write(index, PLACEHOLDER).expect("frontend/dist can be written");
    }
    println!("cargo::rerun-if-changed={}", dist.display());
}
