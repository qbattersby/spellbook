use std::env;
fn main() {
    println!("cargo:rerun-if-env-changed=SPARKLE_FRAMEWORK_DIR");
    println!("cargo:rerun-if-changed=controller.m");
    let dir = env::var("SPARKLE_FRAMEWORK_DIR").expect("Package the app with native/build.sh");
    cc::Build::new()
        .file("controller.m")
        .flag("-fobjc-arc")
        .flag("-fblocks")
        .flag(format!("-F{dir}"))
        .compile("spellbook_updates");
    println!("cargo:rustc-link-search=framework={dir}");
    for name in ["AppKit", "Foundation", "Sparkle"] {
        println!("cargo:rustc-link-lib=framework={name}");
    }
}
