//! Embeds the app icon in the Windows executable: GPUI gives its windows
//! icon resource 1, and Explorer and shortcuts show it too.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // A build-dependency's cfg is the host's, so a Windows build from another
    // host (a type-check) skips the icon.
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let brand = std::path::Path::new("assets/brand");
        println!("cargo:rerun-if-changed=assets/brand/app.rc");
        println!("cargo:rerun-if-changed=assets/brand/app.ico");
        embed_resource::compile(brand.join("app.rc"), embed_resource::ParamsIncludeDirs([brand]))
            .manifest_optional()
            .unwrap();
    }
}
