# Primitive

**Abstract class** · [Object](object.md) → [Spatial](spatial.md) → **Primitive**

A primitive is a shape with a [transform](transforms.md) and a material.
Use a concrete shape as a top-level block.
A `Primitive` block or a child block gives [P003](errors.md#p003).

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`material`](#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Primitive` |
{{#include spatial-properties.md}}

## Material

One material covers the entire surface. Assign it by [name](names.md#references)
to control color and reflections. Shapes that omit `material` share the
[default material](material.md#default-material).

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
