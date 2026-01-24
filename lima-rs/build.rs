use std::env;
use std::path::PathBuf;

fn main() {
    // Get the directory containing the Lima static library
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let lima_lib_dir = PathBuf::from(&manifest_dir).join("..");

    // Tell cargo to look for the static library in the parent directory
    println!("cargo:rustc-link-search=native={}", lima_lib_dir.display());

    // Link the Lima static library
    println!("cargo:rustc-link-lib=static=lima");

    // The C archive may need these system libraries
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
        println!("cargo:rustc-link-lib=framework=Security");
    }

    // Link required C++ stdlib for Go runtime
    #[cfg(target_os = "linux")]
    {
        println!("cargo:rustc-link-lib=dylib=pthread");
        println!("cargo:rustc-link-lib=dylib=dl");
    }

    // Tell cargo to rerun this build script if the library changes
    println!("cargo:rerun-if-changed=../liblima.a");
    println!("cargo:rerun-if-changed=../liblima.h");

    // Optional: Use bindgen to generate bindings from the .h file
    // Uncomment this section if you want to auto-generate bindings from the header
    /*
    let bindings = bindgen::Builder::default()
        .header("../liblima.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
    */
}
