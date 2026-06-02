mod cli;
mod export;
mod mesh;
pub mod mirabuf;
mod parser;
mod stats;
mod validate;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Info { file } => {
            let assembly = parser::load_assembly(file)?;
            stats::print_assembly_info(&assembly);
        }
        Commands::Validate { file, verbose } => {
            let assembly = parser::load_assembly(file)?;
            let results = validate::validate_assembly(&assembly);
            validate::print_validation_results(&results, *verbose);
            if results.has_errors() {
                std::process::exit(1);
            }
        }
        Commands::Stats { file, json } => {
            let assembly = parser::load_assembly(file)?;
            let mesh_stats = stats::compute_mesh_stats(&assembly);
            if *json {
                println!("{}", serde_json::to_string_pretty(&mesh_stats)?);
            } else {
                stats::print_mesh_stats(&mesh_stats);
            }
        }
        Commands::Optimize {
            file,
            output,
            deduplicate,
            decimate,
            decimate_ratio,
        } => {
            let assembly = parser::load_assembly(file)?;
            let meshes = parser::extract_meshes(&assembly)?;
            let mut optimized = meshes;

            if *deduplicate {
                println!("Deduplicating vertices...");
                optimized = optimized
                    .into_iter()
                    .map(|m| mesh::optimize::deduplicate_vertices(m))
                    .collect();
            }

            if *decimate {
                let ratio = *decimate_ratio;
                println!("Decimating meshes to {:.0}% of original...", ratio * 100.0);
                optimized = optimized
                    .into_iter()
                    .map(|m| mesh::optimize::decimate_mesh(m, ratio))
                    .collect();
            }

            let out_path = output.as_deref().unwrap_or("output");
            export::export_meshes(&optimized, out_path)?;
            println!("Exported {} meshes to {}/", optimized.len(), out_path);
        }
        Commands::Export {
            file,
            output,
            format,
        } => {
            let assembly = parser::load_assembly(file)?;
            let meshes = parser::extract_meshes(&assembly)?;
            let out_path = output.as_deref().unwrap_or("output");

            match format.as_str() {
                "obj" => export::export_meshes_obj(&meshes, out_path)?,
                "stl" => export::export_meshes_stl(&meshes, out_path)?,
                "both" => export::export_meshes(&meshes, out_path)?,
                _ => anyhow::bail!("Unsupported format '{}'. Use: obj, stl, both", format),
            }
            println!("Exported {} meshes to {}/", meshes.len(), out_path);
        }
        #[cfg(feature = "database")]
        Commands::Ingest { file, database_url } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(async {
                let assembly = parser::load_assembly(file)?;
                let db_url = match database_url {
                    Some(url) => url.clone(),
                    None => {
                        dotenv::dotenv().ok();
                        std::env::var("DATABASE_URL")
                            .map_err(|_| anyhow::anyhow!("DATABASE_URL not set. Pass --database-url or set DATABASE_URL env var"))?
                    }
                };
                parser::ingest_to_database(&assembly, &db_url).await
            })?;
        }
    }

    Ok(())
}
