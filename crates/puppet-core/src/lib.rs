//! Validate Puppet syntax, build a typed scene, and generate triangle meshes.

mod animation;
mod classes;
mod constants;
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

pub use animation::{Animation, Channel, Keyframe, TransformProperty};
pub use glam::{DVec3, Vec2, Vec3};
use lowering::Lowering;
pub use lowering::{Analysis, CheckReport, Model, Resource, SubtreeError, Texture};
pub use material::{Color, Material, MaterialId, MaterialTextures};
pub use mesh::Mesh;
use registry::ClassRegistry;

static BUILTINS: LazyLock<Lowering> = LazyLock::new(|| {
    let registry = ClassRegistry::new(classes::BUILTINS).expect("invalid built-in classes");
    Lowering::bind(registry).expect("incompatible built-in classes")
});

/// Return warnings or validation errors without retaining sampled animations.
pub fn check(document: &Document) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
    BUILTINS.check(document)
}

/// Return warnings and texture inputs without retaining sampled animations.
pub fn check_with_textures(document: &Document) -> Result<CheckReport, Vec<Diagnostic>> {
    BUILTINS.check_with_textures(document)
}

/// Validate and lint the document without constructing a scene.
pub fn analyze(document: &Document) -> Result<Analysis<'_>, Vec<Diagnostic>> {
    BUILTINS.analyze(document)
}

/// Analyze an in-memory scene fragment without requiring an output declaration.
/// Use `analyze` for complete files.
pub fn analyze_scene(document: &Document) -> Result<Analysis<'_>, Vec<Diagnostic>> {
    BUILTINS.analyze_scene(document)
}

#[derive(Debug, PartialEq)]
pub struct Scene<T = Primitive> {
    roots: Vec<NodeId>,
    nodes: Vec<Node<T>>,
    materials: Vec<Material>,
    animations: Vec<Animation>,
}

impl<T> Scene<T> {
    /// Root nodes in source order. Indices refer to the flat node table.
    pub fn roots(&self) -> &[NodeId] {
        &self.roots
    }

    /// All spatial nodes in depth-first declaration order.
    pub fn nodes(&self) -> &[Node<T>] {
        &self.nodes
    }

    /// Animations in selection order, or declaration order for a whole scene.
    pub fn animations(&self) -> &[Animation] {
        &self.animations
    }

    pub fn materials(&self) -> &[Material] {
        &self.materials
    }
}

#[derive(Debug, PartialEq)]
pub struct Node<T> {
    pub name: Option<String>,
    pub transform: Transform,
    pub children: Vec<NodeId>,
    pub content: NodeContent<T>,
}

/// A transform-only group has neither a mesh nor a material.
#[derive(Debug, PartialEq)]
pub enum NodeContent<T> {
    Empty,
    Geometry { geometry: T, material: MaterialId },
}

impl<T> Node<T> {
    pub fn geometry(&self) -> Option<&T> {
        match &self.content {
            NodeContent::Empty => None,
            NodeContent::Geometry { geometry, .. } => Some(geometry),
        }
    }

    pub fn material(&self) -> Option<MaterialId> {
        match self.content {
            NodeContent::Empty => None,
            NodeContent::Geometry { material, .. } => Some(material),
        }
    }
}

/// Index into one scene's node table, preserved during meshing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeId(usize);

impl NodeId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// Scale along local axes, rotate about the local origin, then translate in meters.
///
/// ```
/// use puppet_core::{Transform, Vec3};
///
/// let transform = Transform {
///     position: Vec3::new(2., 0., 1.),
///     rotation: Vec3::ZERO,
///     scale: Vec3::ONE,
/// };
/// assert_eq!(transform.position.to_array(), [2., 0., 1.]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: Vec3,
    /// Degrees in XYZ component order, applied around intrinsic Y, X, then Z.
    pub rotation: Vec3,
    pub scale: Vec3,
}

#[derive(Debug, PartialEq)]
pub enum Primitive {
    /// A simple local XZ contour with caps at ±half the height.
    ExtrudedPolygon {
        points: Vec<Vec2>,
        height: f32,
    },
    Box {
        size: Vec3,
    },
    /// Triangular ends face ±Z. The ridge runs from back to front.
    Prism {
        size: Vec3,
        left_to_right: f32,
    },
    /// Width along X and depth along Z, facing +Y.
    Plane {
        size: Vec2,
    },
    Sphere {
        radius: f32,
        segments: u32,
        smooth_faces: bool,
    },
    Capsule {
        radius: f32,
        height: f32,
        segments: u32,
        smooth_faces: bool,
    },
    Torus {
        radius_inner: f32,
        radius_outer: f32,
        segments: u32,
        smooth_faces: bool,
    },
    Cylinder {
        radius_top: f32,
        radius_bottom: f32,
        height: f32,
        segments: u32,
        smooth_faces: bool,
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
                children: node.children,
                content: match node.content {
                    NodeContent::Empty => NodeContent::Empty,
                    NodeContent::Geometry { geometry, material } => NodeContent::Geometry {
                        geometry: geometry.into_mesh(),
                        material,
                    },
                },
            })
            .collect();
        Scene {
            roots: self.roots,
            nodes,
            materials: self.materials,
            animations: self.animations,
        }
    }
}

impl Primitive {
    fn into_mesh(self) -> Mesh {
        match self {
            Primitive::ExtrudedPolygon { points, height } => Mesh::extruded_polygon(points, height),
            Primitive::Box { size } => Mesh::cuboid(size),
            Primitive::Prism {
                size,
                left_to_right,
            } => Mesh::prism(size, left_to_right),
            Primitive::Plane { size } => Mesh::plane(size),
            Primitive::Sphere {
                radius,
                segments,
                smooth_faces,
            } => Mesh::round(radius, radius, segments, smooth_faces),
            Primitive::Capsule {
                radius,
                height,
                segments,
                smooth_faces,
            } => Mesh::round(
                radius,
                geometry::half_extent(height),
                segments,
                smooth_faces,
            ),
            Primitive::Torus {
                radius_inner,
                radius_outer,
                segments,
                smooth_faces,
            } => Mesh::torus(radius_inner, radius_outer, segments, smooth_faces),
            Primitive::Cylinder {
                radius_top,
                radius_bottom,
                height,
                segments,
                smooth_faces,
            } => Mesh::cylinder(radius_top, radius_bottom, height, segments, smooth_faces),
        }
    }
}
