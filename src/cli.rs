use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "facet",
    version,
    about = "High-performance mesh optimization and analysis for Mirabuf assembly files",
    long_about = "Facet parses Mirabuf (.mira) protobuf assembly files, validates mesh integrity,\n\
                  computes physical properties, optimizes geometry, and exports to standard formats."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Display assembly metadata and structure summary
    Info {
        /// Path to a .mira file
        file: String,
    },

    /// Validate mesh integrity and report issues
    Validate {
        /// Path to a .mira file
        file: String,
        /// Show detailed per-mesh validation results
        #[arg(short, long)]
        verbose: bool,
    },

    /// Compute and display mesh statistics
    Stats {
        /// Path to a .mira file
        file: String,
        /// Output as JSON
        #[arg(short, long)]
        json: bool,
    },

    /// Optimize meshes (deduplicate, decimate) and export
    Optimize {
        /// Path to a .mira file
        file: String,
        /// Output directory
        #[arg(short, long)]
        output: Option<String>,
        /// Remove duplicate vertices
        #[arg(short, long)]
        deduplicate: bool,
        /// Reduce triangle count
        #[arg(long)]
        decimate: bool,
        /// Target ratio for decimation (0.0-1.0, default 0.5)
        #[arg(long, default_value = "0.5")]
        decimate_ratio: f32,
    },

    /// Export meshes to OBJ or STL format
    Export {
        /// Path to a .mira file
        file: String,
        /// Output directory
        #[arg(short, long)]
        output: Option<String>,
        /// Export format: obj, stl, or both
        #[arg(short, long, default_value = "both")]
        format: String,
    },

    /// Ingest assembly into PostgreSQL database
    #[cfg(feature = "database")]
    Ingest {
        /// Path to a .mira file
        file: String,
        /// Database connection URL (overrides DATABASE_URL env var)
        #[arg(short, long)]
        database_url: Option<String>,
    },
}
