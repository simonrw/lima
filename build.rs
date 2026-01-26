use std::env;
use std::path::PathBuf;

fn main() {
    // Only link to C library when c-library feature is enabled
    let use_c_library = env::var("CARGO_FEATURE_C_LIBRARY").is_ok();

    if !use_c_library {
        println!("cargo:warning=Using mock Lima implementation (no C library required)");
        println!(
            "cargo:warning=To use the real C library, build with: cargo build --features c-library"
        );
        return;
    }

    // Get the directory containing the Lima static library
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let lima_lib_dir = PathBuf::from(&manifest_dir);
    let lib_path = lima_lib_dir.join("liblima.a");

    // Check if the library exists before trying to link
    if !lib_path.exists() {
        println!("cargo:warning=liblima.a not found. Run 'make c-archive' in the repository root.");
        println!("cargo:warning=For testing without the C library, tests will use the mock implementation.");
        // Don't fail the build - tests will use mock automatically
        return;
    }

    // Tell cargo to look for the static library in the parent directory
    println!("cargo:rustc-link-search=native={}", lima_lib_dir.display());

    // Link the Lima static library
    println!("cargo:rustc-link-lib=static=lima");

    // The C archive may need these system libraries
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
        println!("cargo:rustc-link-lib=framework=Security");
        // VZ driver requires Virtualization.framework
        println!("cargo:rustc-link-lib=framework=Virtualization");
        // VZ driver GUI requires AppKit
        println!("cargo:rustc-link-lib=framework=AppKit");
        // Go runtime uses res_9_* functions for DNS resolution
        println!("cargo:rustc-link-lib=dylib=resolv");
    }

    // Link required C++ stdlib for Go runtime
    #[cfg(target_os = "linux")]
    {
        println!("cargo:rustc-link-lib=dylib=pthread");
        println!("cargo:rustc-link-lib=dylib=dl");
    }

    // Tell cargo to rerun this build script if the library changes
    println!("cargo:rerun-if-changed=liblima.a");
    println!("cargo:rerun-if-changed=liblima.h");

    // Optional: Use bindgen to generate bindings from the .h file
    // Uncomment this section if you want to auto-generate bindings from the header
    /*
    let bindings = bindgen::Builder::default()
        .header("liblima.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
    */
}
