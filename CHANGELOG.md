# Changelog

## [0.2.0] - 2026-06-02

### Added
- **CLI interface** with `clap` — proper subcommands replace the hardcoded main function
  - `info` — display assembly metadata, parts, joints, materials summary
  - `validate` — mesh integrity checks (degenerate triangles, out-of-bounds indices, NaN vertices, zero-area faces)
  - `stats` — vertex/triangle counts, bounding box, per-mesh physical properties, JSON output
  - `optimize` — vertex deduplication and triangle decimation pipeline
  - `export` — OBJ and binary STL mesh export
  - `ingest` — database ingestion (preserved from v0.1.0, now behind `database` feature flag)
- **Mesh validation** module with 8 integrity checks per mesh body
- **Mesh statistics** with bounding box computation, signed volume, center of mass
- **Mesh optimization** — vertex deduplication and area-based triangle decimation
- **OBJ export** with vertices, normals, UVs, and indexed faces
- **Binary STL export** with computed face normals
- **12 unit tests** covering mesh utilities, optimization, and geometry math
- **JSON output** for stats (`--json` flag) for CI/scripting integration
- Release profile with LTO and single codegen unit for optimized binaries
- `serde` + `serde_json` for serializable stats output

### Changed
- **Database is now optional** — compile with `--no-default-features` to drop `tokio` and `tokio-postgres`
- Replaced all panicking `unwrap()` calls with proper `anyhow::Result` error handling
- Parser returns `Result` types instead of panicking on malformed input
- Mesh extraction is now a clean pipeline: parse -> extract -> validate/optimize -> export
- Modernized `Cargo.toml` with package metadata, feature flags, and release profile
- Improved `.gitignore` to cover editor swap files, `.env`, and build artifacts

### Fixed
- Fixed unused variable warnings throughout the codebase
- Fixed potential panic in `mesh_from_body` when `triangle_mesh` is `None`
- Fixed potential panic when body has no mesh data
- Properly handle binary mesh format (skip with warning instead of `unimplemented!()` panic)
- Bodies with empty vertices or indices are now skipped with a warning instead of crashing

### Removed
- Hardcoded file path in `main()` — replaced by CLI arguments
- Direct database connection in `main()` — moved to opt-in `ingest` subcommand

## [0.1.0] - 2024-05-11

### Added
- Initial protobuf parser for Mirabuf assembly files
- Basic mesh extraction using parry3d TriMesh
- PostgreSQL storage for parsed assemblies
- Docker Compose setup for local Postgres + Adminer
