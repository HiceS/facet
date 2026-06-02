use std::collections::HashMap;

use crate::parser::ExtractedMesh;

pub fn deduplicate_vertices(mesh: ExtractedMesh) -> ExtractedMesh {
    let vertex_count = mesh.vertex_count();
    if vertex_count == 0 {
        return mesh;
    }

    let has_normals = mesh.normals.len() == mesh.vertices.len();
    let has_uvs = mesh.uvs.len() / 2 * 3 == mesh.vertices.len();

    let mut unique_map: HashMap<[u32; 3], u32> = HashMap::new();
    let mut new_vertices = Vec::new();
    let mut new_normals = Vec::new();
    let mut new_uvs = Vec::new();
    let mut remap = vec![0u32; vertex_count];

    for i in 0..vertex_count {
        let key = [
            mesh.vertices[i * 3].to_bits(),
            mesh.vertices[i * 3 + 1].to_bits(),
            mesh.vertices[i * 3 + 2].to_bits(),
        ];

        let new_idx = match unique_map.get(&key) {
            Some(&idx) => idx,
            None => {
                let idx = new_vertices.len() as u32 / 3;
                unique_map.insert(key, idx);
                new_vertices.extend_from_slice(&mesh.vertices[i * 3..i * 3 + 3]);
                if has_normals {
                    new_normals.extend_from_slice(&mesh.normals[i * 3..i * 3 + 3]);
                }
                if has_uvs {
                    new_uvs.extend_from_slice(&mesh.uvs[i * 2..i * 2 + 2]);
                }
                idx
            }
        };

        remap[i] = new_idx;
    }

    let new_indices: Vec<u32> = mesh.indices.iter().map(|&i| remap[i as usize]).collect();
    let original = vertex_count;
    let deduped = new_vertices.len() / 3;

    if original != deduped {
        println!(
            "  {} dedup: {} -> {} vertices ({:.1}% reduction)",
            mesh.name,
            original,
            deduped,
            (1.0 - deduped as f64 / original as f64) * 100.0
        );
    }

    ExtractedMesh {
        name: mesh.name,
        vertices: new_vertices,
        normals: new_normals,
        uvs: new_uvs,
        indices: new_indices,
    }
}

pub fn decimate_mesh(mesh: ExtractedMesh, target_ratio: f32) -> ExtractedMesh {
    let triangle_count = mesh.triangle_count();
    if triangle_count == 0 {
        return mesh;
    }

    let target_triangles = ((triangle_count as f32 * target_ratio).ceil() as usize).max(1);

    if target_triangles >= triangle_count {
        return mesh;
    }

    let mut triangle_costs: Vec<(usize, f32)> = (0..triangle_count)
        .map(|i| {
            let i0 = mesh.indices[i * 3] as usize;
            let i1 = mesh.indices[i * 3 + 1] as usize;
            let i2 = mesh.indices[i * 3 + 2] as usize;

            let v0 = [
                mesh.vertices[i0 * 3],
                mesh.vertices[i0 * 3 + 1],
                mesh.vertices[i0 * 3 + 2],
            ];
            let v1 = [
                mesh.vertices[i1 * 3],
                mesh.vertices[i1 * 3 + 1],
                mesh.vertices[i1 * 3 + 2],
            ];
            let v2 = [
                mesh.vertices[i2 * 3],
                mesh.vertices[i2 * 3 + 1],
                mesh.vertices[i2 * 3 + 2],
            ];

            let area = triangle_area(&v0, &v1, &v2);
            (i, area)
        })
        .collect();

    triangle_costs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    let keep_count = target_triangles;
    let mut keep_flags = vec![false; triangle_count];
    let to_keep = &triangle_costs[triangle_count - keep_count..];
    for &(idx, _) in to_keep {
        keep_flags[idx] = true;
    }

    let mut new_indices = Vec::with_capacity(keep_count * 3);
    for i in 0..triangle_count {
        if keep_flags[i] {
            new_indices.push(mesh.indices[i * 3]);
            new_indices.push(mesh.indices[i * 3 + 1]);
            new_indices.push(mesh.indices[i * 3 + 2]);
        }
    }

    println!(
        "  {} decimate: {} -> {} triangles ({:.1}% reduction)",
        mesh.name,
        triangle_count,
        keep_count,
        (1.0 - keep_count as f64 / triangle_count as f64) * 100.0
    );

    ExtractedMesh {
        name: mesh.name,
        vertices: mesh.vertices,
        normals: mesh.normals,
        uvs: mesh.uvs,
        indices: new_indices,
    }
}

fn triangle_area(v0: &[f32; 3], v1: &[f32; 3], v2: &[f32; 3]) -> f32 {
    let e1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
    let e2 = [v2[0] - v0[0], v2[1] - v0[1], v2[2] - v0[2]];

    let cross = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];

    0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_mesh() -> ExtractedMesh {
        ExtractedMesh {
            name: "test".to_string(),
            vertices: vec![
                0.0, 0.0, 0.0,
                1.0, 0.0, 0.0,
                0.0, 1.0, 0.0,
                1.0, 1.0, 0.0,
            ],
            normals: vec![
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
            ],
            uvs: vec![],
            indices: vec![0, 1, 2, 1, 3, 2],
        }
    }

    fn make_mesh_with_duplicates() -> ExtractedMesh {
        ExtractedMesh {
            name: "dupes".to_string(),
            vertices: vec![
                0.0, 0.0, 0.0,
                1.0, 0.0, 0.0,
                0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, // duplicate of vertex 0
                1.0, 0.0, 0.0, // duplicate of vertex 1
                1.0, 1.0, 0.0,
            ],
            normals: vec![
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
                0.0, 0.0, 1.0,
            ],
            uvs: vec![],
            indices: vec![0, 1, 2, 3, 4, 5],
        }
    }

    #[test]
    fn test_deduplicate_removes_duplicates() {
        let mesh = make_mesh_with_duplicates();
        assert_eq!(mesh.vertex_count(), 6);
        let result = deduplicate_vertices(mesh);
        assert_eq!(result.vertex_count(), 4);
        assert_eq!(result.triangle_count(), 2);
    }

    #[test]
    fn test_deduplicate_no_duplicates() {
        let mesh = make_test_mesh();
        let original_count = mesh.vertex_count();
        let result = deduplicate_vertices(mesh);
        assert_eq!(result.vertex_count(), original_count);
    }

    #[test]
    fn test_decimate_reduces_triangles() {
        let mesh = make_test_mesh();
        assert_eq!(mesh.triangle_count(), 2);
        let result = decimate_mesh(mesh, 0.5);
        assert_eq!(result.triangle_count(), 1);
    }

    #[test]
    fn test_decimate_ratio_one_no_change() {
        let mesh = make_test_mesh();
        let original_count = mesh.triangle_count();
        let result = decimate_mesh(mesh, 1.0);
        assert_eq!(result.triangle_count(), original_count);
    }

    #[test]
    fn test_triangle_area() {
        let v0 = [0.0, 0.0, 0.0];
        let v1 = [1.0, 0.0, 0.0];
        let v2 = [0.0, 1.0, 0.0];
        let area = triangle_area(&v0, &v1, &v2);
        assert!((area - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_degenerate_triangle_area() {
        let v0 = [0.0, 0.0, 0.0];
        let v1 = [1.0, 0.0, 0.0];
        let v2 = [2.0, 0.0, 0.0]; // collinear
        let area = triangle_area(&v0, &v1, &v2);
        assert!(area < 1e-6);
    }
}
