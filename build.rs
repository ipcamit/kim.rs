use std::env;
use std::path::Path;

fn main() {
    // detect kim-api from environment variables if needed, source ChatGPT
    println!("cargo:rerun-if-env-changed=KIM_API_LIB");
    println!("cargo:rerun-if-env-changed=LD_LIBRARY_PATH");

    if let Ok(lib_path) = env::var("KIM_API_LIB") {
        let lib_dir = Path::new(&lib_path)
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| Path::new(".").to_path_buf());
        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        return;
    }

    if let Ok(ld_paths) = env::var("LD_LIBRARY_PATH") {
        for path in ld_paths.split(':').filter(|p| !p.is_empty()) {
            println!("cargo:rustc-link-search=native={path}");
        }
    }
}
