use anyhow::{Context, Result};
use parry3d::shape::{TriMesh, TriMeshFlags};

use crate::mesh::utils::{flat_to_array3, flat_to_points};
use crate::mirabuf::assembly;

use std::fs;
use std::time::Instant;

pub fn load_assembly(filepath: &str) -> Result<assembly::Assembly> {
    let start = Instant::now();
    let buffer = fs::read(filepath)
        .with_context(|| format!("Failed to read file: {}", filepath))?;

    let assembly: assembly::Assembly = protobuf::Message::parse_from_bytes(&buffer)
        .with_context(|| format!("Failed to parse protobuf from: {}", filepath))?;

    let elapsed = start.elapsed();
    println!(
        "Loaded assembly '{}' in {:.1}ms ({:.1} MB)",
        assembly.info.name,
        elapsed.as_secs_f64() * 1000.0,
        buffer.len() as f64 / (1024.0 * 1024.0)
    );

    Ok(assembly)
}

pub struct ExtractedMesh {
    pub name: String,
    pub vertices: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
}

impl ExtractedMesh {
    pub fn vertex_count(&self) -> usize {
        self.vertices.len() / 3
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn to_trimesh(&self) -> Result<TriMesh> {
        if self.vertices.is_empty() || self.indices.is_empty() {
            anyhow::bail!("Cannot create TriMesh from empty mesh '{}'", self.name);
        }

        let points = flat_to_points(&self.vertices);
        let indices = flat_to_array3(&self.indices);

        let flags = TriMeshFlags::from_bits(0b0110111)
            .unwrap_or(TriMeshFlags::empty());

        Ok(TriMesh::with_flags(points, indices, flags))
    }
}

pub fn extract_meshes(assembly: &assembly::Assembly) -> Result<Vec<ExtractedMesh>> {
    let parts = &assembly.data.parts;
    let part_definitions = &parts.part_definitions;
    let mut meshes = Vec::new();

    for (id, definition) in part_definitions {
        for (body_idx, body) in definition.bodies.iter().enumerate() {
            let body_name = if body.info.name.is_empty() {
                format!("{}__body_{}", id, body_idx)
            } else {
                format!("{}__{}", id, body.info.name)
            };

            let triangle_mesh = match &body.triangle_mesh.mesh_type {
                Some(mesh_type) => mesh_type,
                None => continue,
            };

            match triangle_mesh {
                assembly::triangle_mesh::Mesh_type::Mesh(m) => {
                    let verts: Vec<f32> = m.verts.iter().map(|n| (*n * 0.1) as f32).collect();
                    let indices: Vec<u32> = m.indices.iter().map(|n| (*n) as u32).collect();
                    let normals: Vec<f32> = m.normals.clone();
                    let uvs: Vec<f32> = m.uv.clone();

                    if indices.is_empty() || verts.is_empty() {
                        eprintln!("Warning: Skipping body '{}' - empty vertices or indices", body_name);
                        continue;
                    }

                    meshes.push(ExtractedMesh {
                        name: body_name,
                        vertices: verts,
                        normals,
                        uvs,
                        indices,
                    });
                }
                assembly::triangle_mesh::Mesh_type::Bmesh(_) => {
                    eprintln!("Warning: Binary mesh format not yet supported for body '{}'", body_name);
                }
            }
        }
    }

    println!("Extracted {} meshes from {} part definitions", meshes.len(), part_definitions.len());
    Ok(meshes)
}

#[allow(dead_code)]
pub fn build_combined_trimesh(assembly: &assembly::Assembly) -> Result<Option<TriMesh>> {
    let meshes = extract_meshes(assembly)?;
    let mut combined: Option<TriMesh> = None;

    for mesh in &meshes {
        match mesh.to_trimesh() {
            Ok(tri) => {
                if let Some(ref mut existing) = combined {
                    existing.append(&tri);
                } else {
                    combined = Some(tri);
                }
            }
            Err(e) => eprintln!("Warning: Skipping mesh '{}': {}", mesh.name, e),
        }
    }

    Ok(combined)
}
