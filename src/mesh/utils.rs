use nalgebra::{Isometry3, Matrix3, Point3, Rotation3, Translation3, UnitQuaternion};
use parry3d::{math::Isometry, shape::SharedShape};

use crate::mirabuf::assembly;

pub fn flat_to_points(vec_data: &[f32]) -> Vec<Point3<f32>> {
    vec_data.chunks_exact(3).map(Point3::from_slice).collect()
}

pub fn flat_to_array3(vec_data: &[u32]) -> Vec<[u32; 3]> {
    vec_data
        .chunks_exact(3)
        .map(|n| {
            n.try_into()
                .expect("Cannot convert &[u32] to [u32; 3]")
        })
        .collect()
}

#[allow(dead_code)]
pub fn vec_to_isometry(spatial_matrix: &[f32], scale: f32) -> Isometry<f32> {
    let mat = Matrix3::new(
        spatial_matrix[0],
        spatial_matrix[1],
        spatial_matrix[2],
        spatial_matrix[4],
        spatial_matrix[5],
        spatial_matrix[6],
        spatial_matrix[8],
        spatial_matrix[9],
        spatial_matrix[10],
    );

    let rot = Rotation3::from_matrix(&mat);
    let quat = UnitQuaternion::from_rotation_matrix(&rot);

    let translation = Translation3::new(
        spatial_matrix[3] * scale,
        spatial_matrix[7] * scale,
        spatial_matrix[11] * scale,
    );

    Isometry3::from_parts(translation, quat)
}

#[allow(dead_code)]
pub fn part_definition_to_convex_shapes(
    definition: &assembly::PartDefinition,
) -> Vec<SharedShape> {
    let mut shape_vec = Vec::new();

    for body in &definition.bodies {
        let mesh = match &body.triangle_mesh.mesh_type {
            Some(m) => m,
            None => continue,
        };

        match mesh {
            assembly::triangle_mesh::Mesh_type::Mesh(m) => {
                let verts: Vec<f32> = m.verts.iter().map(|n| (*n * 0.1) as f32).collect();
                if let Some(shape) = SharedShape::convex_hull(&flat_to_points(&verts)) {
                    shape_vec.push(shape);
                }
            }
            assembly::triangle_mesh::Mesh_type::Bmesh(_) => {}
        }
    }

    shape_vec
}

#[allow(dead_code)]
pub fn shapes_to_compound_collider(shapes: Vec<SharedShape>) -> Option<SharedShape> {
    if shapes.is_empty() {
        return None;
    }

    let collider: Vec<(Isometry<f32>, SharedShape)> = shapes
        .into_iter()
        .map(|shape| (Isometry::<f32>::identity(), shape))
        .collect();

    Some(SharedShape::compound(collider))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flat_to_points() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let points = flat_to_points(&data);
        assert_eq!(points.len(), 2);
        assert_eq!(points[0], Point3::new(1.0, 2.0, 3.0));
        assert_eq!(points[1], Point3::new(4.0, 5.0, 6.0));
    }

    #[test]
    fn test_flat_to_points_empty() {
        let data: Vec<f32> = vec![];
        let points = flat_to_points(&data);
        assert!(points.is_empty());
    }

    #[test]
    fn test_flat_to_points_remainder_ignored() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let points = flat_to_points(&data);
        assert_eq!(points.len(), 1);
    }

    #[test]
    fn test_flat_to_array3() {
        let data = vec![0, 1, 2, 3, 4, 5];
        let arrays = flat_to_array3(&data);
        assert_eq!(arrays.len(), 2);
        assert_eq!(arrays[0], [0, 1, 2]);
        assert_eq!(arrays[1], [3, 4, 5]);
    }

    #[test]
    fn test_vec_to_isometry_identity() {
        #[rustfmt::skip]
        let identity_matrix: Vec<f32> = vec![
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
        ];
        let iso = vec_to_isometry(&identity_matrix, 1.0);
        let expected = Isometry3::identity();
        assert!((iso.translation.vector - expected.translation.vector).norm() < 1e-5);
    }

    #[test]
    fn test_vec_to_isometry_with_translation() {
        #[rustfmt::skip]
        let matrix: Vec<f32> = vec![
            1.0, 0.0, 0.0, 10.0,
            0.0, 1.0, 0.0, 20.0,
            0.0, 0.0, 1.0, 30.0,
        ];
        let iso = vec_to_isometry(&matrix, 0.1);
        assert!((iso.translation.x - 1.0).abs() < 1e-5);
        assert!((iso.translation.y - 2.0).abs() < 1e-5);
        assert!((iso.translation.z - 3.0).abs() < 1e-5);
    }
}
