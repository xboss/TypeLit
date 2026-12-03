fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=packaging/windows/app.rc");
    println!("cargo:rerun-if-changed=packaging/windows/AppIcon.ico");

    let result = embed_resource::compile(
        "packaging/windows/app.rc",
        embed_resource::ParamsIncludeDirs(&["packaging/windows"]),
    )
    .manifest_required();

    if let Err(err) = result {
        panic!("Failed to embed Windows resources: {err:?}");
    }
}
