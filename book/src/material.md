# Material

[Object](object.md) → **Material**

A material controls surface color and reflections. Use the material's
[name](names.md#references) in the shape's [`material` property](properties.md#material).

```puppet
{{#include ../../examples/red_cube.puppet}}
```

```sh
cargo run -- bake examples/red_cube.puppet -o output/red_cube.glb
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`albedo_color`](#albedo_color) | [Color](types.md#colors) | Surface color in sRGB | `#FFFFFF` (white) | `Material` |
| [`metallic`](#metallic) | [Float](types.md#numeric-types) | Nonmetal (`0`) to metal (`1`) | `0` | `Material` |
| [`roughness`](#roughness) | [Float](types.md#numeric-types) | Smooth (`0`) to rough (`1`) | `1` | `Material` |

A material has no dimensions or transforms. Nesting a material inside a
shape never assigns it to the shape. Set `material` on each shape that
uses it. A shape inside a material also needs an explicit reference. A model containing only
materials fails with [P004](errors.md#p004).

## Default material

All shapes that omit [`material`](properties.md#material) share one unnamed
material in the GLB. Its properties match `Material plain {}` — white,
nonmetallic and fully rough. A named material uses the same defaults
for any properties you omit.

## Surface color {#albedo_color}

Use six hexadecimal digits after `#`. Puppet converts the opaque sRGB color
to linear RGB for export. Lighting can make the same color appear lighter
on one face and darker on another. To apply an image, use the
[UV coordinates](uv.md) in a 3D editor.

## Metallic {#metallic}

Use `metallic: 1` for bare metal and `metallic: 0` for surfaces such as
plastic or wood. On a metal, `albedo_color` tints the reflections.

## Roughness {#roughness}

Use a low value such as `roughness: 0.1` for sharp reflections on a polished
surface. Increase it toward `1` to blur the reflections. Both `roughness`
and `metallic` accept numbers from 0 to 1 inclusive. Values outside this
range give [P005](errors.md#p005).

## Share a material

```puppet
Box left { width: 1 height: 1 depth: 1 position_x: -1 material: ocean }
Cylinder right {
    radius_top: 0.5
    radius_bottom: 0.5
    height: 1
    position_x: 1
    material: ocean
}

Material ocean { albedo_color: #3498DB }
```

The box and cylinder both refer to `ocean`. Changing the color once
repaints both shapes. Puppet exports two nodes and one material. Separately
named materials stay independent even when their properties match.

Only named materials can be referenced. Puppet checks every declaration.
Both commands report [W001](errors.md#w001) for each unused material,
including anonymous ones. Unused materials stay out of the GLB.

## Compare reflections

View these spheres from the front (+Z) with an environment map in your
viewer. The top row is metal. The bottom row is nonmetal. From left to
right, roughness increases from 0.1 to 0.5 to 1, blurring the reflections.
The last sphere uses the shared default material.

```puppet
{{#include ../../examples/materials.puppet}}
```

```sh
cargo run -- bake examples/materials.puppet -o output/materials.glb
```
