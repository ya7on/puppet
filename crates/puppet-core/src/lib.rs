//! Validate Puppet syntax, build a typed scene, and generate triangle meshes.

mod classes;
mod constraints;
mod diagnostics;
mod geometry;
mod hir;
mod ids;
mod lint;
mod lowering;
mod material;
mod mesh;
mod parameter;
mod registry;
mod semantic;
mod symbols;
mod types;

use std::sync::LazyLock;

use puppet_parser::{Diagnostic, Document};

pub use lowering::Analysis;
use lowering::Lowering;
pub use material::{Color, Material, MaterialId};
pub use mesh::Mesh;
use registry::ClassRegistry;

static BUILTINS: LazyLock<Lowering> = LazyLock::new(|| {
    let registry = ClassRegistry::new(classes::BUILTINS).expect("invalid built-in classes");
    Lowering::bind(registry).expect("incompatible built-in classes")
});

/// Validate and lint the document without constructing a scene.
pub fn analyze(document: &Document) -> Result<Analysis<'_>, Vec<Diagnostic>> {
    BUILTINS.analyze(document)
}

#[derive(Debug, PartialEq)]
pub struct Scene<T = Primitive> {
    nodes: Vec<Node<T>>,
    materials: Vec<Material>,
}

impl<T> Scene<T> {
    pub fn nodes(&self) -> &[Node<T>] {
        &self.nodes
    }

    pub fn materials(&self) -> &[Material] {
        &self.materials
    }
}

#[derive(Debug, PartialEq)]
pub struct Node<T> {
    pub name: Option<String>,
    pub transform: Transform,
    pub geometry: T,
    pub material: MaterialId,
}

/// Scale along local axes, rotate about the local origin, then translate in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: [f32; 3],
    /// Degrees in XYZ component order, applied around intrinsic Y, X, then Z.
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

#[derive(Debug, PartialEq)]
pub enum Primitive {
    /// A simple local XZ contour with caps at ±half the height.
    ExtrudedPolygon {
        points: Vec<[f32; 2]>,
        height: f32,
    },
    Box {
        size: [f32; 3],
    },
    /// Triangular ends face ±Z. The ridge runs from back to front.
    Prism {
        size: [f32; 3],
        left_to_right: f32,
    },
    /// Width along X and depth along Z, facing +Y.
    Plane {
        size: [f32; 2],
    },
    Sphere {
        radius: f32,
        segments: u32,
    },
    Capsule {
        radius: f32,
        height: f32,
        segments: u32,
    },
    Torus {
        radius_inner: f32,
        radius_outer: f32,
        segments: u32,
    },
    Cylinder {
        radius_top: f32,
        radius_bottom: f32,
        height: f32,
        segments: u32,
    },
}

impl Scene {
    pub fn into_meshes(self) -> Scene<Mesh> {
        let nodes = self
            .nodes
            .into_iter()
            .map(|node| Node {
                name: node.name,
                transform: node.transform,
                material: node.material,
                geometry: match node.geometry {
                    Primitive::ExtrudedPolygon { points, height } => {
                        Mesh::extruded_polygon(points, height)
                    }
                    Primitive::Box { size } => Mesh::cuboid(size),
                    Primitive::Prism {
                        size,
                        left_to_right,
                    } => Mesh::prism(size, left_to_right),
                    Primitive::Plane { size } => Mesh::plane(size),
                    Primitive::Sphere { radius, segments } => Mesh::round(radius, radius, segments),
                    Primitive::Capsule {
                        radius,
                        height,
                        segments,
                    } => Mesh::round(radius, geometry::half_extent(height), segments),
                    Primitive::Torus {
                        radius_inner,
                        radius_outer,
                        segments,
                    } => Mesh::torus(radius_inner, radius_outer, segments),
                    Primitive::Cylinder {
                        radius_top,
                        radius_bottom,
                        height,
                        segments,
                    } => Mesh::cylinder(radius_top, radius_bottom, height, segments),
                },
            })
            .collect();
        Scene {
            nodes,
            materials: self.materials,
        }
    }
}
