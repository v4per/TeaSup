fn main() {
    let protoc = protoc_bin_vendored::protoc_bin_path().expect("vendored protoc");
    std::env::set_var("PROTOC", protoc);
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let proto_root = std::path::PathBuf::from("proto");
    let files = [
        "proto/teasup/v1/envelope.proto",
        "proto/teasup/v1/media.proto",
        "proto/teasup/v1/ipc.proto",
        "proto/teasup/v1/files.proto",
        "proto/teasup/v1/input.proto",
        "proto/teasup/v1/terminal.proto",
        "proto/teasup/v1/network.proto",
        "proto/teasup/v1/traffic.proto",
        "proto/teasup/v1/classroom.proto",
    ];
    let mut cfg = prost_build::Config::new();
    cfg.out_dir(&out_dir);
    cfg.compile_protos(&files, &[proto_root]).unwrap();
    println!("cargo:rerun-if-changed=proto");
}
