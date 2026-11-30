
fn main() {
    cxx_build::bridge("src/ffi.rs")
        .file("src/core/finders/finder_bridge.cpp")
        .file("src/core/lib/RP/RPGolConfig.cpp")
        .file("src/core/lib/RP/RPUtlRandom.cpp")
        .file("src/core/lib/RP/RPGolWindSet.cpp")
        .file("src/core/lib/Sp2/Sp2GolConfig.cpp")
        .file("src/core/util_zlib.cpp")
        .flag_if_supported("-std=c++17")
        .flag_if_supported("-O3")
        .include("src/core/finders")
        .include("src/core")
        .compile("finder_bridge");

    println!("cargo:rustc-link-lib=z");

    println!("cargo:rerun-if-changed=src/ffi.rs");
    println!("cargo:rerun-if-changed=src/core/finders/finder_bridge.cpp");
    println!("cargo:rerun-if-changed=src/core/lib/RP/RPGolConfig.cpp");
    println!("cargo:rerun-if-changed=src/core/lib/RP/RPUtlRandom.cpp");
    println!("cargo:rerun-if-changed=src/core/lib/RP/RPGolWindSet.cpp");
    println!("cargo:rerun-if-changed=src/core/lib/Sp2/Sp2GolConfig.cpp");
    println!("cargo:rerun-if-changed=src/core/util_zlib.cpp");

    println!("cargo:rerun-if-changed=src/core/finders");
    println!("cargo:rerun-if-changed=src/core");
}
