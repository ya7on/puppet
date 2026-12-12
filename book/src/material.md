# Material

**Concrete class** · Extends [`Object`](object.md)

A material gives a shape a solid, opaque color. To color a cube, give the
material a name and use it in the [`material` property](primitive.md#properties)
of the cube.

```puppet
{{#include ../../examples/red_cube.puppet}}
```

```sh
cargo run -- bake examples/red_cube.puppet -o output/red_cube.glb
```

Open the result in a glTF viewer. The cube is red. Its faces may look
lighter or darker depending on the lighting.

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| `albedo_color` | [Color](types.md#colors) | Base color of the surface in sRGB | `#FFFFFF` (white) | `Material` |

A material has no dimensions, transforms or child blocks. Declare it at the
top level, anywhere in the file. The model must include at least one
concrete [primitive](primitive.md).

## Share a material

```puppet
Box left  { width: 1 height: 1 depth: 1 position_x: -1 material: ocean }
Cylinder right { radius_top: 0.5 radius_bottom: 0.5 height: 1 position_x: 1 material: ocean }

Material ocean { albedo_color: #3498DB }
```

Change the color once to repaint both shapes. Puppet exports one shared
material. With `Material ocean {}`, both shapes use white. If you omit the
`material` property on a shape, the viewer uses the default glTF material.

Names are optional. Only named materials can be referenced. Puppet checks
every declaration. If no shape references a material, both `check` and `bake`
report [`W001`](errors.md#w001). Puppet leaves unused materials out of the GLB.
