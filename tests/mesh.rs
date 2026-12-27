//! Mesh files, read back against the mesh they were written from. The models are built with the
//! kernel alone: a mesh writer asks for nothing of the kit's.

use nacre::prelude::*;
use nacre::store::Handle;
use nacre::topo::Solid;
use nacre_kit::mesh::to_obj;
use std::collections::HashSet;

fn extrude(m: &mut Model, profile: Profile2d, dist: f64) -> Handle<Solid> {
    let frame = SketchFrame::world(m, Axis::Z);
    let op = Operation::Extrude {
        frame,
        profile,
        dist,
    };
    match apply(m, &op).expect("a world-plane extrude") {
        OpOutput::Extrude { solid, .. } => solid,
        other => panic!("an extrude answers with its solid: {other:?}"),
    }
}

fn disk(m: &mut Model, center: [f64; 2], radius: f64, height: f64) -> Handle<Solid> {
    let circle = Ring2d::circle(Point2::from_array(center), radius).expect("a circle");
    let profile = from_paths(vec![circle]).expect("one region").remove(0);
    extrude(m, profile, height)
}

fn bored_plate() -> Model {
    let mut m = Model::new();
    let corners = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let rectangle = Profile2d::polygon(corners.map(Point2::from_array).to_vec()).expect("a plate");
    let plate = extrude(&mut m, rectangle, 1.0);
    let bore = disk(&mut m, [2.0, 1.5], 0.7, 1.0);
    boolean(&mut m, BoolKind::Cut, plate, bore).expect("the bore");
    m
}

fn rod() -> Model {
    let mut m = Model::new();
    disk(&mut m, [0.1, -0.3], 1.3, 2.0);
    m
}

/// The numbers after a line's tag, as the bits they read back to.
fn bits(rest: &str) -> [u64; 3] {
    let c: Vec<u64> = rest
        .split(' ')
        .map(|t| t.parse::<f64>().expect("a number").to_bits())
        .collect();
    c.try_into().expect("three numbers")
}

/// **The OBJ is the mesh, nothing more and nothing moved**: a `v` per vertex, in order and to the
/// bit; an `f` per triangle, in order, whose corners are the triangle's in its own order, numbered
/// from 1, each paired with the normal the mesh gives that corner, to the bit; and no normal
/// written twice or for no corner.
#[test]
fn an_obj_is_its_mesh() {
    for (name, m) in [("bored plate", bored_plate()), ("rod", rod())] {
        let mesh = tessellate(&m, &TessConfig::default()).expect("the model meshes");
        let text = to_obj(&m, &mesh);

        let (mut v, mut vn, mut corners) = (Vec::new(), Vec::new(), Vec::new());
        let mut used = HashSet::new();
        for line in text.lines() {
            match line.split_once(' ').expect("a tag and the rest") {
                ("#", _) => {}
                ("v", rest) => v.push(bits(rest)),
                ("vn", rest) => vn.push(bits(rest)),
                ("f", rest) => {
                    let triangle: Vec<_> = rest
                        .split(' ')
                        .map(|c| {
                            let (at, normal) = c.split_once("//").expect("a corner has a normal");
                            let place = |n: &str| n.parse::<usize>().expect("a number") - 1;
                            used.insert(place(normal));
                            // A normal is written before the first face that uses it.
                            (v[place(at)], vn[place(normal)], place(at))
                        })
                        .collect();
                    corners.push(triangle);
                }
                _ => panic!("{name}: {line}"),
            }
        }

        let place = |p: nacre::math::Point3| p.as_array().map(f64::to_bits);
        let positions: Vec<_> = mesh.vertices.iter().map(|(_, x)| place(x.pos)).collect();
        assert_eq!(v, positions, "{name}");
        let drawn: Vec<Vec<_>> = mesh
            .triangles
            .iter()
            .map(|(th, tri)| {
                let normals = mesh.corner_normals(&m, th);
                let corner = |(at, n): (Handle<_>, Vector3)| {
                    let normal = n.as_array().map(f64::to_bits);
                    (
                        place(mesh.vertices.get(at).pos),
                        normal,
                        at.index() as usize,
                    )
                };
                tri.vertices.into_iter().zip(normals).map(corner).collect()
            })
            .collect();
        assert_eq!(corners, drawn, "{name}");
        assert_eq!(vn.len(), vn.iter().collect::<HashSet<_>>().len(), "{name}");
        assert_eq!(vn.len(), used.len(), "{name}");
    }
}

/// An empty mesh is a file with no geometry.
#[test]
fn an_empty_mesh_is_a_header() {
    let m = Model::new();
    let mesh = tessellate(&m, &TessConfig::default()).expect("nothing to refuse");
    assert_eq!(to_obj(&m, &mesh), "# OBJ written by nacre-kit\n");
}
