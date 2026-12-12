# Puppet reference

Describe a 3D model in a `.puppet` file and export it as binary glTF (`.glb`).
[Bake your first model](first-model.md).

```puppet
Capsule body {
    radius: 0.3
    height: 1.4
    position_y: 0.7
    material: jade
}
Material jade { albedo_color: #27AE83 }
```

The [capsule](capsule.md) is [1.4 m tall](properties.md#height) including both ends.
Its [center](spatial.md#position_y) sits 0.7 m above the ground, so the bottom
touches Y = 0. The name `jade` [refers to the material](names.md#references) below.

## Built-in classes

- [![](shapes/box.svg)Box](box.md)
- [![](shapes/plane.svg)Plane](plane.md)
- [![](shapes/cylinder.svg)Cylinder](cylinder.md)
- [![](shapes/sphere.svg)Sphere](sphere.md)
- [![](shapes/capsule.svg)Capsule](capsule.md)
- [![](shapes/material.svg)Material](material.md)

[Browse all properties](properties.md) · [Read the class tree](object.md#reading-the-class-tree)

## Language and geometry

| Topic | Look up |
| --- | --- |
| [Files and blocks](syntax.md) | [Names](syntax.md#names) · [Comments](syntax.md#whitespace-and-comments) · [Grammar](syntax.md#grammar) |
| [Objects and references](names.md) | [Inheritance](names.md#classes-and-objects) · [Scope](names.md#scope) · [Shared materials](names.md#references) |
| [Properties and defaults](values.md) | [Omitted values](values.md#omitted-properties) · [Limits](values.md#segments) · [Related properties](values.md#related-properties) |
| [Types and literals](types.md) | [Numbers](types.md#numeric-types) · [Colors](types.md#colors) · [Precision](types.md#bounds-and-precision) |
| [Coordinates](coordinates.md) | [Local and world axes](transforms.md#local-and-world-axes) · [Ring orientation](coordinates.md#round-shapes) |
| [Transforms](transforms.md) | [Scale](spatial.md#scale) · [Rotation order](transforms.md#rotation-order) · [Placement](transforms.md#placing-a-shape-on-a-surface) |
| [UV mapping](uv.md) | [Plane and box](uv.md#plane-and-box) · [Round shapes](uv.md#round-shapes) · [Limits](uv.md#limits) |

## Working with a model

- [Bake your first model](first-model.md) or [stack boxes into a tower](tower.md).
- Run [`check`](check.md) to validate a file or [`bake`](bake.md) to write a binary glTF file (`.glb`).
- [Look up an error or warning](errors.md#look-up-a-code) by its code.

Press <kbd>/</kbd> to search for a class, property or diagnostic.
