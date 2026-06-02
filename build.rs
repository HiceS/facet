extern crate protobuf_codegen;

// Example custom build script.
fn main() {
    // Tell Cargo that if the given file changes, to rerun this build script.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/protos");

    protobuf_codegen::Codegen::new()
        // Use `protoc` parser, optional.
        .pure()
        // Use `protoc-bin-vendored` bundled protoc command, optional.
        // .protoc_path(&protoc_bin_vendored::protoc_bin_path().unwrap())
        // All inputs and imports from the inputs must reside in `includes` directories.
        .includes(&["src/protos"])
        // Inputs must reside in some of include paths.
        .input("src/protos/assembly.proto")
        .input("src/protos/joint.proto")
        .input("src/protos/material.proto")
        .input("src/protos/motor.proto")
        .input("src/protos/signal.proto")
        .input("src/protos/types.proto")
        // Specify output directory relative to Cargo output directory.
        .out_dir(r"src/mirabuf")
        .run_from_script();

    println!("Done with build")
}
