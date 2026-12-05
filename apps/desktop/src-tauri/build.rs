fn main() {
    let core_root = std::path::Path::new("../../../core");

    cc::Build::new()
        .include(core_root.join("include"))
        .file(core_root.join("src/core.c"))
        .file(core_root.join("src/ai.c"))
        .file(core_root.join("src/ai_hardware.c"))
        .flag_if_supported("-std=c11")
        .warnings(true)
        .compile("excodes_core");

    println!("cargo:rerun-if-changed=../../../core/include/excodes/core.h");
    println!("cargo:rerun-if-changed=../../../core/include/excodes/ai.h");
    println!("cargo:rerun-if-changed=../../../core/src/core.c");
    println!("cargo:rerun-if-changed=../../../core/src/ai.c");
    println!("cargo:rerun-if-changed=../../../core/src/ai_hardware.c");

    tauri_build::build()
}
