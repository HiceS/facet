use parry3d::mass_properties::details::trimesh_signed_volume_and_center_of_mass;
use serde::Serialize;

use crate::mirabuf::assembly;
use crate::parser;

#[derive(Serialize)]
pub struct MeshStats {
    pub assembly_name: String,
    pub total_parts: usize,
    pub total_instances: usize,
    pub total_meshes: usize,
    pub total_vertices: usize,
    pub total_triangles: usize,
    pub total_normals: usize,
    pub meshes_with_uvs: usize,
    pub bounding_box: Option<BoundingBox>,
    pub per_mesh: Vec<PerMeshStats>,
}

#[derive(Serialize)]
pub struct BoundingBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub size: [f32; 3],
}

#[derive(Serialize)]
pub struct PerMeshStats {
    pub name: String,
    pub vertices: usize,
    pub triangles: usize,
    pub has_normals: bool,
    pub has_uvs: bool,
    pub signed_volume: f64,
    pub center_of_mass: [f64; 3],
}

pub fn compute_mesh_stats(assembly: &assembly::Assembly) -> MeshStats {
    let parts = &assembly.data.parts;
    let meshes = parser::extract_meshes(assembly).unwrap_or_default();

    let mut total_vertices = 0;
    let mut total_triangles = 0;
    let mut total_normals = 0;
    let mut meshes_with_uvs = 0;
    let mut per_mesh = Vec::new();

    let mut global_min = [f32::INFINITY; 3];
    let mut global_max = [f32::NEG_INFINITY; 3];
    let mut has_any_verts = false;

    for mesh in &meshes {
        let vert_count = mesh.vertex_count();
        let tri_count = mesh.triangle_count();
        let has_normals = !mesh.normals.is_empty();
        let has_uvs = !mesh.uvs.is_empty();

        total_vertices += vert_count;
        total_triangles += tri_count;
        if has_normals {
            total_normals += mesh.normals.len() / 3;
        }
        if has_uvs {
            meshes_with_uvs += 1;
        }

        for chunk in mesh.vertices.chunks_exact(3) {
            has_any_verts = true;
            global_min[0] = global_min[0].min(chunk[0]);
            global_min[1] = global_min[1].min(chunk[1]);
            global_min[2] = global_min[2].min(chunk[2]);
            global_max[0] = global_max[0].max(chunk[0]);
            global_max[1] = global_max[1].max(chunk[1]);
            global_max[2] = global_max[2].max(chunk[2]);
        }

        let (signed_volume, com) = match mesh.to_trimesh() {
            Ok(tri) => {
                let (vol, com) =
                    trimesh_signed_volume_and_center_of_mass(tri.vertices(), tri.indices());
                (vol as f64, [com.x as f64, com.y as f64, com.z as f64])
            }
            Err(_) => (0.0, [0.0, 0.0, 0.0]),
        };

        per_mesh.push(PerMeshStats {
            name: mesh.name.clone(),
            vertices: vert_count,
            triangles: tri_count,
            has_normals,
            has_uvs,
            signed_volume,
            center_of_mass: com,
        });
    }

    let bounding_box = if has_any_verts {
        Some(BoundingBox {
            min: global_min,
            max: global_max,
            size: [
                global_max[0] - global_min[0],
                global_max[1] - global_min[1],
                global_max[2] - global_min[2],
            ],
        })
    } else {
        None
    };

    MeshStats {
        assembly_name: assembly.info.name.clone(),
        total_parts: parts.part_definitions.len(),
        total_instances: parts.part_instances.len(),
        total_meshes: meshes.len(),
        total_vertices,
        total_triangles,
        total_normals,
        meshes_with_uvs,
        bounding_box,
        per_mesh,
    }
}

pub fn print_mesh_stats(stats: &MeshStats) {
    println!("\n=== Mesh Statistics: {} ===", stats.assembly_name);
    println!("Part definitions:  {}", stats.total_parts);
    println!("Part instances:    {}", stats.total_instances);
    println!("Mesh bodies:       {}", stats.total_meshes);
    println!("Total vertices:    {}", stats.total_vertices);
    println!("Total triangles:   {}", stats.total_triangles);
    println!("Total normals:     {}", stats.total_normals);
    println!("Meshes with UVs:   {}", stats.meshes_with_uvs);

    if let Some(bb) = &stats.bounding_box {
        println!("\nBounding Box:");
        println!(
            "  Min: ({:.3}, {:.3}, {:.3})",
            bb.min[0], bb.min[1], bb.min[2]
        );
        println!(
            "  Max: ({:.3}, {:.3}, {:.3})",
            bb.max[0], bb.max[1], bb.max[2]
        );
        println!(
            "  Size: {:.3} x {:.3} x {:.3}",
            bb.size[0], bb.size[1], bb.size[2]
        );
    }

    if stats.per_mesh.len() <= 20 {
        println!("\nPer-mesh breakdown:");
        for m in &stats.per_mesh {
            println!(
                "  {}: {} verts, {} tris, vol={:.4}",
                m.name, m.vertices, m.triangles, m.signed_volume
            );
        }
    } else {
        println!(
            "\n({} meshes total - use --json for full per-mesh data)",
            stats.per_mesh.len()
        );

        let mut sorted: Vec<&PerMeshStats> = stats.per_mesh.iter().collect();
        sorted.sort_by(|a, b| b.triangles.cmp(&a.triangles));
        println!("\nTop 10 meshes by triangle count:");
        for m in sorted.iter().take(10) {
            println!(
                "  {}: {} verts, {} tris",
                m.name, m.vertices, m.triangles
            );
        }
    }
}

pub fn print_assembly_info(assembly: &assembly::Assembly) {
    println!("\n=== Assembly Info ===");
    println!("Name:      {}", assembly.info.name);
    println!("GUID:      {}", assembly.info.GUID);
    println!("Version:   {}", assembly.info.version);
    println!("Dynamic:   {}", assembly.dynamic);

    let parts = &assembly.data.parts;
    println!("\nParts:");
    println!("  Definitions: {}", parts.part_definitions.len());
    println!("  Instances:   {}", parts.part_instances.len());

    let joints = &assembly.data.joints;
    println!("\nJoints:");
    println!("  Definitions: {}", joints.joint_definitions.len());
    println!("  Instances:   {}", joints.joint_instances.len());
    println!("  Rigid groups: {}", joints.rigid_groups.len());
    println!("  Motors:      {}", joints.motor_definitions.len());

    let materials = &assembly.data.materials;
    println!("\nMaterials:");
    println!("  Physical: {}", materials.physicalMaterials.len());
    println!("  Appearances: {}", materials.appearances.len());

    if assembly.thumbnail.data.is_empty() {
        println!("\nThumbnail: None");
    } else {
        println!(
            "\nThumbnail: {}x{} {} ({} bytes)",
            assembly.thumbnail.width,
            assembly.thumbnail.height,
            assembly.thumbnail.extension,
            assembly.thumbnail.data.len()
        );
    }

    let phys = &assembly.physical_data;
    if phys.mass > 0.0 || phys.volume > 0.0 {
        println!("\nPhysical Properties:");
        println!("  Mass:    {:.4} kg", phys.mass);
        println!("  Volume:  {:.4} cm^3", phys.volume);
        println!("  Density: {:.6} kg/cm^3", phys.density);
        println!("  Area:    {:.4} cm^2", phys.area);
        if let Some(com) = &phys.com.0 {
            println!(
                "  CoM:     ({:.4}, {:.4}, {:.4})",
                com.x, com.y, com.z
            );
        }
    }
}
