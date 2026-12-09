fn main() -> Result<(), Box<dyn std::error::Error>> {
    std::env::set_var("PROTOC", protoc_bin_vendored::protoc_bin_path()?);
    // Clients only: the gateway serves nothing over gRPC. The files are copies
    // of the services' contracts, which a test holds byte for byte.
    tonic_prost_build::configure()
        .build_server(false)
        .compile_protos(&["proto/metric.proto", "proto/catalogue.proto"], &["proto"])?;
    println!("cargo:rerun-if-changed=proto");
    Ok(())
}
