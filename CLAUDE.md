# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Build
cargo build              # debug
cargo build --release    # optimized (LTO, single codegen unit)
cargo build --no-default-features  # omits tokio + tokio-postgres

# Test
cargo test                          # all tests
cargo test mesh::optimize           # tests in a specific module
cargo test test_deduplicate         # single test by name

# Run against the included test file
cargo run -- info test_files/1425-2019_v26.mira
cargo run -- validate test_files/1425-2019_v26.mira --verbose
cargo run -- stats test_files/1425-2019_v26.mira --json
cargo run -- optimize test_files/1425-2019_v26.mira --output ./out --deduplicate --decimate
cargo run -- export test_files/1425-2019_v26.mira --output ./out --format both

# Database (optional feature, requires Docker)
docker compose up -d   # starts Postgres on :5432, Adminer on :8080
cargo run -- ingest test_files/1425-2019_v26.mira --database-url "postgres://root:password@localhost:5432/db"
```

## Architecture

The pipeline is linear: **parse → extract → validate / optimize → export**.

`parser::load_assembly` reads a `.mira` file (zip-compressed protobuf) into an `assembly::Assembly`. `parser::extract_meshes` then walks `assembly.data.parts.part_definitions`, pulling triangle mesh data from each body into `ExtractedMesh` structs. Vertex coordinates are scaled by `0.1` at extraction time (Mirabuf stores them in tenths).

`ExtractedMesh` is the central type throughout: it holds flat `Vec<f32>` arrays for vertices/normals/UVs and a flat `Vec<u32>` for indices, all in groups of 3 (or 2 for UVs). Helper methods `vertex_count()` and `triangle_count()` divide by 3. `to_trimesh()` converts to a `parry3d::TriMesh` for physics math.

The Mirabuf protobuf bindings in `src/mirabuf/` are **auto-generated** by `build.rs` from the `.proto` files in `src/protos/`. Do not hand-edit them. Regeneration happens automatically on `cargo build` if any `.proto` or `build.rs` changes.

The `database` feature flag (on by default) gates the `ingest` subcommand and its `tokio`/`tokio-postgres` dependencies. Compile with `--no-default-features` to get a lighter binary for mesh-only workflows.

### Key data flow

```
.mira file
  └─ parser::load_assembly()          → assembly::Assembly (protobuf struct)
       └─ parser::extract_meshes()    → Vec<ExtractedMesh>
            ├─ validate::validate_assembly()   (8 checks per mesh body)
            ├─ mesh::optimize::deduplicate_vertices()
            ├─ mesh::optimize::decimate_mesh() (area-based, keeps largest triangles)
            └─ export::export_meshes_obj() / export_meshes_stl()
```

### Notable details

- Decimation strategy is **area-based**: smallest triangles are dropped first. This is fast but not topology-aware — expect seams on heavy decimation.
- `validate` exits with code 1 on errors (useful for CI). Warnings do not fail the process.
- `stats --json` outputs `MeshStats` which is fully `serde::Serialize` — safe to pipe to `jq`.
- `mesh::utils` contains geometry helpers (`flat_to_points`, `vec_to_isometry`, convex hull wrapping) that are currently dead-code outside of tests — they exist for future physics/simulation integration.
- The `Bmesh` (binary mesh) variant in the protobuf is skipped with a warning; only `Mesh` (indexed triangle mesh) is currently supported.
