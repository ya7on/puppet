# Puppet reference

Describe 3D models and textures in a `.puppet` file. Export GLBs and PNGs.
[Bake your first model](first-model.md).

```puppet
Capsule body {
    radius: 0.3
    height: 1.4
    position_y: 0.7
    material: jade
}
Material jade { albedo_color: #27AE83 }

Model { input: body output: "reference.glb" }
```

The [capsule](capsule.md) is [1.4 m tall](properties.md#height) including both ends.
Its [center](spatial.md#position_y) sits 0.7 m above the ground, so the bottom
touches Y = 0. The name `jade` [refers to the material](names.md#references) below.

## Built-in classes

Declare one or more models or textures. Each model selects a shape or a group with geometry.

| Class | Use for | Required properties |
| --- | --- | --- |
| [Object](object.md) | Group declarations in the source | None |
| [Spatial](spatial.md) | Move, rotate or scale parts together | None |
| [Box](box.md) | A solid block or cube | [`width`](box.md#width), [`height`](box.md#height), [`depth`](box.md#depth) |
| [Prism](prism.md) | A roof or wedge | [`width`](prism.md#width), [`height`](prism.md#height), [`depth`](prism.md#depth) |
| [Plane](plane.md) | A one-sided surface without thickness | [`width`](plane.md#width), [`depth`](plane.md#depth) |
| [Cylinder](cylinder.md) | A column, cone or prism | [`radius_top`](cylinder.md#radius_top), [`radius_bottom`](cylinder.md#radius_bottom), [`height`](cylinder.md#height) |
| [Sphere](sphere.md) | A ball | [`radius`](sphere.md#radius) |
| [Capsule](capsule.md) | A cylinder with rounded ends | [`radius`](capsule.md#radius), [`height`](capsule.md#height) |
| [Torus](torus.md) | A ring with a round tube | [`radius_inner`](torus.md#radius_inner), [`radius_outer`](torus.md#radius_outer) |
| [ExtrudedPolygon](extruded-polygon.md) | A solid with a custom outline | [`points`](extruded-polygon.md#points), [`height`](extruded-polygon.md#height) |
| [Animation](animation.md) | Play tracks together | [`tracks`](animation.md#tracks) |
| [Track](track.md) | Animate one component | [`target`](track.md#target), [`parameter`](track.md#parameter), [`keys`](track.md#keys) |
| [TextureNode](texture-node.md) | Supply solid black pixels | None |
| [Blend](blend.md) | Pass through the first image source | [`a`](blend.md#a), [`b`](blend.md#b) |
| [Mix](mix.md) | Interpolate two inputs | [`a`](blend.md#a), [`b`](blend.md#b) |
| [Noise](noise.md) | Supply black pixels with a seed property | None |
| [WhiteNoise](white-noise.md) | Generate grayscale grain | None |
| [Texture](texture.md) | Save a PNG | [`input`](texture.md#input), [`output`](resource.md#output) |
| [Resource](resource.md) | Declare an output path without writing a file | [`output`](resource.md#output) |
| [Model](model.md) | Export a spatial subtree to GLB | [`input`](model.md#input), [`output`](resource.md#output) |
| [Material](material.md) | Surface color and reflections | None |

[Browse all properties](properties.md) · [Read the class tree](object.md#reading-the-class-tree)

## Language and geometry

| Topic | Look up |
| --- | --- |
| [Files and blocks](syntax.md) | [Names](syntax.md#names) · [Comments](syntax.md#whitespace-and-comments) · [Grammar](syntax.md#grammar) |
| [Objects and references](names.md) | [Inheritance](names.md#classes-and-objects) · [Scope](names.md#scope) · [Shared materials](names.md#references) |
| [Properties and defaults](values.md) | [Omitted values](values.md#omitted-properties) · [Limits](values.md#segments) · [Related properties](values.md#related-properties) |
| [Constants and arithmetic](constants.md) | [Scope](constants.md#names-and-scope) · [Operators](constants.md#operators) · [Numeric results](constants.md#numeric-results) |
| [Types and literals](types.md) | [Numbers](types.md#numeric-types) · [Booleans](types.md#booleans) · [Strings](types.md#strings) · [Colors](types.md#colors) · [Precision](types.md#bounds-and-precision) |
| [Coordinates](coordinates.md) | [Local and world axes](transforms.md#local-and-world-axes) · [Ring orientation](coordinates.md#round-shapes) |
| [Transforms](transforms.md) | [Scale](spatial.md#scale) · [Rotation order](transforms.md#rotation-order) · [Placement](transforms.md#placing-a-shape-on-a-surface) |
| [UV mapping](uv.md) | [Plane and box](uv.md#plane-and-box) · [Round shapes](uv.md#round-shapes) · [Limits](uv.md#limits) |

## Working with a model

- [Bake your first model](first-model.md), [stack boxes into a tower](tower.md) or [turn a character’s head](hierarchy.md).
- Run [`check`](check.md) to validate a file or [`bake`](bake.md) to write a binary glTF file (`.glb`).
- [Look up an error or warning](errors.md#look-up-a-code) by its code.

Press <kbd>/</kbd> to search for a class, property or diagnostic.
