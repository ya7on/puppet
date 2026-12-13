# Material

[Object](object.md) → **Material**

A material controls surface color and reflections. Use the material's
[name](names.md#references) in the shape's [`material` property](properties.md#material).

```puppet
{{#include ../../examples/red_cube.puppet}}
```

```sh
cargo run -- bake examples/red_cube.puppet
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`albedo_color`](#albedo_color) | [Color](types.md#colors) | Surface color in sRGB | `#FFFFFF` (white) | `Material` |
| [`metallic`](#metallic) | [Float](types.md#numeric-types) | Nonmetal (`0`) to metal (`1`) | `0`, or `1` with a metallic map | `Material` |
| [`roughness`](#roughness) | [Float](types.md#numeric-types) | Smooth (`0`) to rough (`1`) | `1` | `Material` |
| [`albedo_texture`](#albedo_texture) | [String](types.md#strings) | Color image path | None | `Material` |
| [`metallic_texture`](#metallic_texture) | [String](types.md#strings) | Metal mask path | None | `Material` |
| [`roughness_texture`](#roughness_texture) | [String](types.md#strings) | Roughness map path | None | `Material` |

A material has no dimensions or transforms. Nesting a material inside a
shape never assigns it to the shape. Set `material` on each shape that
uses it. A shape inside a material also needs an explicit reference. A model containing only
materials fails with [P004](errors.md#p004).

## Default material

All shapes that omit [`material`](properties.md#material) share one unnamed
material in the GLB. Its properties match `Material plain {}` — white,
nonmetallic and fully rough. Adding a metallic map changes the default
metallic factor to `1`.

## Surface color {#albedo_color}

Use six hexadecimal digits after `#`. Puppet converts the opaque sRGB color
to linear RGB for export. Lighting can make the same color appear lighter
on one face and darker on another. With an albedo map this color tints the image.

## Metallic {#metallic}

Use `metallic: 1` for bare metal and `metallic: 0` for surfaces such as
plastic or wood. On a metal, `albedo_color` tints the reflections.

## Roughness {#roughness}

Use a low value such as `roughness: 0.1` for sharp reflections on a polished
surface. Increase it toward `1` to blur the reflections. Both `roughness`
and `metallic` accept numbers from 0 to 1 inclusive. Values outside this
range give [P005](errors.md#p005).

## Texture files

Try this bead with gold bands over blue enamel. The three PNG files live
in the [textures directory](https://github.com/ya7on/puppet/tree/master/examples/textures)
beside the example. Use a viewer with environment lighting to see the reflections.

```puppet
{{#include ../../examples/textures.puppet}}
```

```sh
cargo run -- bake examples/textures.puppet
```

Use any subset of the maps. Quote each PNG or JPEG path. Relative paths
start in the folder containing the `.puppet` file. Empty paths give
[P005](errors.md#p005). Both commands check all maps, including those
on unused materials. Missing or invalid external images give [P006](errors.md#p006).
The GLB embeds the maps used by shapes and uses their [generated UVs](uv.md).

### Generate a map in the same file

Give any map the same quoted path as a [Texture](texture.md) output.
Here the surface uses one pattern for both color and roughness.

```puppet
{{#include ../../examples/speckle.puppet}}
```

```sh
cargo run -- check examples/speckle.puppet
cargo run -- bake examples/speckle.puppet
```

`check` uses the size declared in the texture. You can run it before the
first PNG exists. `bake` writes `examples/speckle.png` and embeds the fresh
pixels in `examples/speckle.glb`, even if an older PNG was already there.
Declaration order does not matter. You can combine a generated map with
an external one. Use the same spelling and capitalization as the output
to ensure a match on a clean checkout.

A material can also use a symbolic link to a declared PNG. For example,
if `alias.png` points to `speckle.png`, you can use
`albedo_texture: "alias.png"` before the first bake. A relative link
target starts in the directory containing the link.

### Albedo texture {#albedo_texture}

Use an sRGB image. White `albedo_color` keeps the original colors. A tint
multiplies the image in linear RGB. The surface stays opaque even if the
image has an alpha channel. The image can have its own dimensions.

### Metallic texture {#metallic_texture}

Use a grayscale image with black for enamel and white for exposed metal.
The map sets the default `metallic` to `1`. Setting `metallic: 0` explicitly
makes the whole surface nonmetallic.

### Roughness texture {#roughness_texture}

Black gives sharp reflections and white gives blurred reflections.
Set `roughness: 0.5` to halve the roughness at every pixel.

Both scalar maps use the red channel as a linear value from 0 to 1.
When you supply both, use identical pixel dimensions or Puppet reports
[P006](errors.md#p006). Puppet packs them together for glTF automatically.

## Share a material

```puppet
Spatial assembly {
    Box left { width: 1 height: 1 depth: 1 position_x: -1 material: ocean }
    Cylinder right {
        radius_top: 0.5
        radius_bottom: 0.5
        height: 1
        position_x: 1
        material: ocean
    }

    Material ocean { albedo_color: #3498DB }
}

Model { input: assembly output: "material.glb" }
```

The box and cylinder both refer to `ocean`. Changing the color once
repaints both shapes. Both child nodes share one material. Separately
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
cargo run -- bake examples/materials.puppet
```
