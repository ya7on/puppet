# Material

**Concrete class** · [Object](object.md) → **Material**

A material gives a shape a solid, opaque color. Use the material's
[name](names.md#references) in the shape's [`material` property](primitive.md#material).

```puppet
Material red { albedo_color: #FF0000 }
Box cube { width: 1 height: 1 depth: 1 material: red }
```

Top level · Optional [name](names.md) · No child blocks

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`albedo_color`](#albedo_color) | [Color](types.md#colors) | Surface color in sRGB | `#FFFFFF` | `Material` |

A material has no dimensions or transforms. A model containing only
materials fails with [P004](errors.md#p004).

## Surface color {#albedo_color}

Use six hexadecimal digits after `#`. A material with an empty body
defaults to white. A shape with no material assignment uses the viewer's
glTF default. These cases produce different data in the GLB.

Puppet converts the sRGB color to linear RGB for export. The surface is
opaque and nonmetallic. The light in a viewer can make the same color
appear lighter on one face and darker on another. To apply an image,
use the [UV coordinates](uv.md) in a 3D editor.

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
repaints both shapes. Puppet exports two nodes and one material.

Only named materials can be referenced. Puppet checks every declaration.
Both commands report [W001](errors.md#w001) for each unused material,
including anonymous ones. Unused materials stay out of the GLB.

To bake the red cube above, run the following command from the repository root.

```sh
cargo run -- bake examples/red_cube.puppet -o output/red_cube.glb
```
