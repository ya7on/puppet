# Primitive

**Abstract class** · [Object](object.md) → [Spatial](spatial.md) → **Primitive**

A primitive is a shape with a [transform](transforms.md) and an optional
surface material. Use a concrete shape as a top-level block.
A `Primitive` block or a child block gives [P003](errors.md#p003).

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`material`](#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | None | `Primitive` |
{{#include spatial-properties.md}}

## Material

A shape can refer to one material. Assign it by [name](names.md#references)
to cover the entire surface. When you omit `material`, the GLB contains
no material assignment for that shape. A viewer uses its glTF default.

## A painted slab {#example}

```puppet
Box slab { width: 3 height: 0.1 depth: 2 material: stone }
Material stone { albedo_color: #8694A1 }
```

The [height](box.md#height) makes the slab 10 cm thick. Its center defaults
to the origin, so the faces sit 5 cm above and below Y = 0. The assigned
color covers all six faces.

## Export

[`bake`](bake.md) creates one root node per shape in source order. Each
node keeps its name and transform and references a triangle mesh with
[UV coordinates](uv.md). Shapes
remain separate even when they touch or overlap. Referenced materials
are [shared resources](material.md#share-a-material).
