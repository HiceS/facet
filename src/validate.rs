use crate::mirabuf::assembly;
use crate::parser;

#[derive(Debug)]
#[allow(dead_code)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub mesh_name: String,
    pub message: String,
}

pub struct ValidationResults {
    pub issues: Vec<ValidationIssue>,
    pub meshes_checked: usize,
    pub total_vertices: usize,
    pub total_triangles: usize,
}

impl ValidationResults {
    pub fn has_errors(&self) -> bool {
        self.issues
            .iter()
            .any(|i| matches!(i.severity, Severity::Error))
    }

    pub fn error_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| matches!(i.severity, Severity::Error))
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| matches!(i.severity, Severity::Warning))
            .count()
    }
}

pub fn validate_assembly(assembly: &assembly::Assembly) -> ValidationResults {
    let meshes = match parser::extract_meshes(assembly) {
        Ok(m) => m,
        Err(e) => {
            return ValidationResults {
                issues: vec![ValidationIssue {
                    severity: Severity::Error,
                    mesh_name: "<assembly>".to_string(),
                    message: format!("Failed to extract meshes: {}", e),
                }],
                meshes_checked: 0,
                total_vertices: 0,
                total_triangles: 0,
            };
        }
    };

    let mut issues = Vec::new();
    let mut total_vertices = 0;
    let mut total_triangles = 0;

    if assembly.info.name.is_empty() {
        issues.push(ValidationIssue {
            severity: Severity::Warning,
            mesh_name: "<assembly>".to_string(),
            message: "Assembly has no name".to_string(),
        });
    }

    if assembly.info.GUID.is_empty() {
        issues.push(ValidationIssue {
            severity: Severity::Warning,
            mesh_name: "<assembly>".to_string(),
            message: "Assembly has no GUID".to_string(),
        });
    }

    for mesh in &meshes {
        total_vertices += mesh.vertex_count();
        total_triangles += mesh.triangle_count();

        if mesh.vertices.is_empty() {
            issues.push(ValidationIssue {
                severity: Severity::Error,
                mesh_name: mesh.name.clone(),
                message: "Mesh has no vertices".to_string(),
            });
            continue;
        }

        if mesh.indices.is_empty() {
            issues.push(ValidationIssue {
                severity: Severity::Error,
                mesh_name: mesh.name.clone(),
                message: "Mesh has no indices".to_string(),
            });
            continue;
        }

        if mesh.vertices.len() % 3 != 0 {
            issues.push(ValidationIssue {
                severity: Severity::Error,
                mesh_name: mesh.name.clone(),
                message: format!(
                    "Vertex count ({}) is not a multiple of 3",
                    mesh.vertices.len()
                ),
            });
        }

        if mesh.indices.len() % 3 != 0 {
            issues.push(ValidationIssue {
                severity: Severity::Error,
                mesh_name: mesh.name.clone(),
                message: format!(
                    "Index count ({}) is not a multiple of 3",
                    mesh.indices.len()
                ),
            });
        }

        let max_vertex_idx = mesh.vertex_count() as u32;
        let mut has_oob = false;
        for &idx in &mesh.indices {
            if idx >= max_vertex_idx {
                if !has_oob {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        mesh_name: mesh.name.clone(),
                        message: format!(
                            "Index {} out of bounds (vertex count: {})",
                            idx, max_vertex_idx
                        ),
                    });
                    has_oob = true;
                }
            }
        }

        let mut degenerate_count = 0;
        for tri in mesh.indices.chunks_exact(3) {
            if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
                degenerate_count += 1;
            }
        }
        if degenerate_count > 0 {
            issues.push(ValidationIssue {
                severity: Severity::Warning,
                mesh_name: mesh.name.clone(),
                message: format!(
                    "{} degenerate triangles (shared vertex indices)",
                    degenerate_count
                ),
            });
        }

        let mut zero_area_count = 0;
        for tri in mesh.indices.chunks_exact(3) {
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            let i2 = tri[2] as usize;

            if i0 * 3 + 2 < mesh.vertices.len()
                && i1 * 3 + 2 < mesh.vertices.len()
                && i2 * 3 + 2 < mesh.vertices.len()
            {
                let v0 = &mesh.vertices[i0 * 3..i0 * 3 + 3];
                let v1 = &mesh.vertices[i1 * 3..i1 * 3 + 3];
                let v2 = &mesh.vertices[i2 * 3..i2 * 3 + 3];

                let e1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
                let e2 = [v2[0] - v0[0], v2[1] - v0[1], v2[2] - v0[2]];
                let cross = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                let area_sq = cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2];

                if area_sq < 1e-12 {
                    zero_area_count += 1;
                }
            }
        }
        if zero_area_count > 0 {
            issues.push(ValidationIssue {
                severity: Severity::Warning,
                mesh_name: mesh.name.clone(),
                message: format!("{} near-zero area triangles", zero_area_count),
            });
        }

        for v in &mesh.vertices {
            if v.is_nan() || v.is_infinite() {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    mesh_name: mesh.name.clone(),
                    message: "Contains NaN or Infinite vertex coordinates".to_string(),
                });
                break;
            }
        }

        if !mesh.normals.is_empty() && mesh.normals.len() != mesh.vertices.len() {
            issues.push(ValidationIssue {
                severity: Severity::Warning,
                mesh_name: mesh.name.clone(),
                message: format!(
                    "Normal count ({}) doesn't match vertex count ({})",
                    mesh.normals.len() / 3,
                    mesh.vertex_count()
                ),
            });
        }
    }

    ValidationResults {
        issues,
        meshes_checked: meshes.len(),
        total_vertices,
        total_triangles,
    }
}

pub fn print_validation_results(results: &ValidationResults, verbose: bool) {
    println!("\n=== Mesh Validation Report ===");
    println!(
        "Checked {} meshes ({} vertices, {} triangles)",
        results.meshes_checked, results.total_vertices, results.total_triangles
    );

    let errors = results.error_count();
    let warnings = results.warning_count();

    if results.issues.is_empty() {
        println!("All checks passed!");
        return;
    }

    if verbose {
        for issue in &results.issues {
            let severity_str = match issue.severity {
                Severity::Error => "ERROR",
                Severity::Warning => "WARN ",
                Severity::Info => "INFO ",
            };
            println!("  [{}] {}: {}", severity_str, issue.mesh_name, issue.message);
        }
    }

    println!("\nSummary: {} errors, {} warnings", errors, warnings);

    if errors > 0 {
        println!("VALIDATION FAILED");
    } else {
        println!("Validation passed with warnings");
    }
}
