//! Embeds the Windows resources (`app.rc`) into the executable: the manifest
//! (modern controls, no elevation), the icon and the logo bitmaps.

fn main() {
    // The resources only apply to the Windows executable, not to `cargo test` on Linux.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=app.manifest");
        println!("cargo:rerun-if-changed=assets");
        // Fails the build if the resources cannot be compiled, rather than shipping
        // an executable without its manifest.
        embed_resource::compile("app.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
