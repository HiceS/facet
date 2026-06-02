# Facet

A high-performance mesh optimization and analysis tool for [Mirabuf](https://github.com/HiceS/mirabuf) assembly files (.mira).

Facet parses protobuf-encoded CAD assembly data, validates mesh integrity, computes physical properties, optimizes geometry, and exports to standard 3D formats.

## Features

- **Parse** Mirabuf protobuf assembly files (60+ MB files in ~1 second)
- **Validate** mesh integrity — degenerate triangles, out-of-bounds indices, NaN coordinates, zero-area faces
- **Analyze** — vertex/triangle counts, bounding boxes, signed volume, center of mass, per-mesh statistics
- **Optimize** — vertex deduplication and area-based triangle decimation
- **Export** to OBJ (with normals and UVs) and binary STL
- **Ingest** into PostgreSQL for indexed storage (optional, behind feature flag)

## Installation

```bash
# Clone and build
git clone https://github.com/HiceS/facet.git
cd facet
cargo build --release

# Without database support (drops tokio + postgres dependencies)
cargo build --release --no-default-features
```

## Usage

```bash
# Display assembly info (parts, joints, materials, physical properties)
facet info model.mira

# Validate mesh integrity
facet validate model.mira --verbose

# Compute mesh statistics
facet stats model.mira
facet stats model.mira --json    # machine-readable output

# Export meshes to OBJ and STL
facet export model.mira --output ./meshes --format both
facet export model.mira --output ./meshes --format obj
facet export model.mira --output ./meshes --format stl

# Optimize meshes (deduplicate vertices, decimate triangles)
facet optimize model.mira --output ./optimized --deduplicate
facet optimize model.mira --output ./optimized --deduplicate --decimate --decimate-ratio 0.5

# Ingest into PostgreSQL (requires database feature)
facet ingest model.mira --database-url "postgres://user:pass@localhost:5432/db"
```

## Architecture

```
src/
├── main.rs          # Entry point, CLI dispatch
├── cli.rs           # clap CLI definition
├── parser.rs        # Mirabuf protobuf parsing and mesh extraction
├── validate.rs      # Mesh integrity validation (8 checks per mesh)
├── stats.rs         # Statistics computation and display
├── export.rs        # OBJ and binary STL exporters
├── mesh/
│   ├── mod.rs
│   ├── utils.rs     # Geometry utilities (point conversion, isometry, convex hull)
│   └── optimize.rs  # Vertex deduplication and triangle decimation
├── mirabuf/         # Auto-generated protobuf bindings
└── protos/          # Protobuf schema definitions
```

## Protobuf Schema

Facet uses the Mirabuf protobuf schema to represent CAD assemblies:

- **Assembly** — top-level container with metadata, physical properties, and hierarchy
- **Parts** — definitions (unique geometry) and instances (placed copies with transforms)
- **Joints** — rotational, prismatic, and custom joints with limits, dynamics, and motor references
- **Materials** — physical materials (density, friction, strength) and visual appearances (color, roughness)
- **Signals** — I/O signal definitions for motor control

## Development

```bash
# Run tests
cargo test

# Build in debug mode
cargo build

# Run against test file
cargo run -- info test_files/1425-2019_v26.mira

# Docker Compose for local Postgres (for ingest command)
docker compose up -d
```

## License

MIT
