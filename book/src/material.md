# Material

**Concrete class** · Extends [`Object`](object.md)

A material controls color and reflections. To color a cube, give the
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
| `metallic` | [Float](types.md#numeric-types) | Nonmetal (`0`) to metal (`1`) | `0` | `Material` |
| `roughness` | [Float](types.md#numeric-types) | Smooth (`0`) to rough (`1`) | `1` | `Material` |

Both numbers accept values from 0 to 1 inclusive. Values outside this
range produce [P005](errors.md#p005). A shape without a `material` uses
the same white, rough, nonmetallic surface as `Material plain {}`. All
such shapes share one unnamed material in the GLB.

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
material. Separately named materials stay independent, even when their
properties match.

Names are optional. Only named materials can be referenced. Puppet checks
every declaration. If no shape references a material, both `check` and `bake`
report [`W001`](errors.md#w001). Puppet leaves unused materials out of the GLB.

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
