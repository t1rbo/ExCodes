fn main() {
    let core_install = cmake::Config::new("../../..")
        .define("EXCODES_BUILD_TESTS", "OFF")
        .build();

    println!(
        "cargo:rustc-link-search=native={}",
        core_install.join("lib").display()
    );
    println!("cargo:rustc-link-lib=static=excodes_core");
    println!("cargo:rerun-if-changed=../../../CMakeLists.txt");
    println!("cargo:rerun-if-changed=../../../core");

    tauri_build::build()
}
