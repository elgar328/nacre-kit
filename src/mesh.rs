//! Mesh files — a [`Tessellation`] written out as text.
//!
//! The kernel hands out a mesh and writes no mesh file: a mesh file is the mesh transcribed, with
//! nothing left to decide exactly. Each format is one function here, and takes the mesh and the
//! model it was built from, so it serves a model built with the kernel alone as well.
//! [`BuildOutput::export_obj`](crate::BuildOutput::export_obj) is the same for what a build shows.
//!
//! What a file holds is decided where the mesh is built: every live solid
//! (`nacre::tess::tessellate`) or the ones given (`nacre::tess::tessellate_solids`).

use nacre::tess::Tessellation;
use nacre::topo::Model;
use std::collections::HashMap;
use std::fmt::Write;

/// The mesh as Wavefront OBJ text: its vertices, then its triangles, each in the mesh's own order,
/// and at every corner the normal of the corner's face (`Tessellation::corner_normals`) — so a
/// viewer shades a cylinder round and keeps its rims sharp.
///
/// `model` must be the model `mesh` was built from.
pub fn to_obj(model: &Model, mesh: &Tessellation) -> String {
    let mut out = String::from("# OBJ written by nacre-kit\n");
    for (_, v) in mesh.vertices.iter() {
        let [x, y, z] = v.pos.as_array();
        writeln!(out, "v {x} {y} {z}").unwrap();
    }
    // One `vn` line per normal not written before (equal bits), just ahead of its first use.
    let mut normals: HashMap<[u64; 3], usize> = HashMap::new();
    for (th, tri) in mesh.triangles.iter() {
        let [na, nb, nc] = mesh.corner_normals(model, th).map(|n| {
            let [x, y, z] = n.as_array();
            let next = normals.len() + 1;
            *normals
                .entry([x, y, z].map(f64::to_bits))
                .or_insert_with(|| {
                    writeln!(out, "vn {x} {y} {z}").unwrap();
                    next
                })
        });
        // OBJ numbers from 1.
        let [a, b, c] = tri.vertices.map(|v| v.index() + 1);
        writeln!(out, "f {a}//{na} {b}//{nb} {c}//{nc}").unwrap();
    }
    out
}
