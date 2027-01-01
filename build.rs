fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set PROTOC environment variable to point to the vendored protoc binary
    std::env::set_var("PROTOC", protoc_bin_vendored::protoc_bin_path().unwrap());

    let protos = [
        "proto/aegis_runtime.proto",
        "proto/seal_gateway.proto",
        "proto/aegis_cluster.proto",
        "proto/embedding.proto",
        "proto/aegis_remote_storage.proto",
        "proto/aegis_cortex.proto",
        "proto/aegis_execution_events.proto",
        "proto/aegis_platform_identity.proto",
        "proto/aegis_edge_run.proto",
        "proto/aegis_node_config.proto",
    ];

    tonic_prost_build::configure()
        .build_server(true)
        .build_client(true)
        .compile_protos(&protos, &["proto"])?;

    Ok(())
}
