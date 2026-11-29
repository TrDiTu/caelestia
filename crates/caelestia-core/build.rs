use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let proto_dir = manifest_dir.join("../../shell/plugin/src/Caelestia/Services/QuickShare/proto");

    let protos = [
        "device_to_device_messages.proto",
        "offline_wire_formats.proto",
        "securegcm.proto",
        "securemessage.proto",
        "ukey.proto",
        "wire_format.proto",
    ];

    let proto_paths: Vec<PathBuf> = protos
        .iter()
        .map(|name| {
            let p = proto_dir.join(name);
            println!("cargo:rerun-if-changed={}", p.display());
            p
        })
        .collect();
    println!("cargo:rerun-if-changed={}", proto_dir.display());

    prost_build::compile_protos(&proto_paths, &[proto_dir])?;
    Ok(())
}
