fn main() {
    let core_root = std::path::Path::new("../../../core");

    // Core lifecycle and public C ABI are implemented in C++20.
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .include(core_root.join("include"))
        .file(core_root.join("src/core.cpp"))
        .warnings(true)
        .compile("excodes_core_cpp");

    // Portable system and language-registry modules remain C11.
    cc::Build::new()
        .include(core_root.join("include"))
        .file(core_root.join("src/ai.c"))
        .file(core_root.join("src/ai_hardware.c"))
        .file(core_root.join("src/language.c"))
        .flag_if_supported("-std=c11")
        .warnings(true)
        .compile("excodes_core_c");

    for path in [
        "include/excodes/core.h",
        "include/excodes/ai.h",
        "include/excodes/language.h",
        "src/core.cpp",
        "src/ai.c",
        "src/ai_hardware.c",
        "src/language.c",
    ] {
        println!("cargo:rerun-if-changed=../../../core/{path}");
    }

    tauri_build::build()
}
