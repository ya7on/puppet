# Property index

Find a property by its spelling in a `.puppet` file. Follow a class link
to see where the property is defined. [Inherited properties](object.md#reading-the-class-tree)
work directly on each shape.

| Group | Properties |
| --- | --- |
| Blending | [`a`](#a) · [`b`](#b) · [`factor`](#factor) |
| Generation | [`seed`](#seed) · [`scale`](#scale) |
| Exports | [`input`](#input) · [`output`](#output) · [`animations`](#animations) |
| Dimensions | [`width`](#width) · [`height`](#height) · [`depth`](#depth) |
| Prism ridge | [`left_to_right`](#left_to_right) |
| Polygon outline | [`points`](#points) |
| Round shapes | [`radius`](#radius) · [`radius_top`](#radius_top) · [`radius_bottom`](#radius_bottom) · [`segments`](#segments) · [`smooth_faces`](#smooth_faces) |
| Torus radii | [`radius_inner`](#radius_inner) · [`radius_outer`](#radius_outer) |
| Position | [`position_x`](#position_x) · [`position_y`](#position_y) · [`position_z`](#position_z) |
| Rotation | [`rotation_x`](#rotation_x) · [`rotation_y`](#rotation_y) · [`rotation_z`](#rotation_z) |
| Scale | [`scale_x`](#scale_x) · [`scale_y`](#scale_y) · [`scale_z`](#scale_z) |
| Animation | [`tracks`](#tracks) · [`target`](#target) · [`parameter`](#parameter) · [`keys`](#keys) |
| Surface | [`material`](#material) · [`albedo_color`](#albedo_color) · [`metallic`](#metallic) · [`roughness`](#roughness) |
| Textures | [`albedo_texture`](#albedo_texture) · [`metallic_texture`](#metallic_texture) · [`roughness_texture`](#roughness_texture) |

## a

[Blend](blend.md#a) · Required `Ref<TextureNode>`. First image source.
A plain Blend passes this input through.

## b

[Blend](blend.md#b) · Required `Ref<TextureNode>`. Second image source.
Blend checks this input. Mix uses it according to the factor.

## factor

[Mix](mix.md#factor) · Float from 0 through 1. Defaults to 0.5.
Sets the share of the second input.

## seed

[Noise](noise.md#seed) · Signed 64-bit Int. Defaults to 0.
WhiteNoise uses the seed. A plain Noise stays black.

## scale

[WhiteNoise](white-noise.md#scale) · Int from 1 through 4294967295.
Defaults to 256 cells per axis.

## input

[Texture](texture.md#input) · Required `Ref<TextureNode>`. Name an image source.

[Model](model.md#input) · Required `Ref<Spatial>`. Name the shape or group to export.

## output

[Resource](resource.md#output) · Required [String](types.md#strings).
A file path relative to the source directory. Each Model and Texture
needs a unique path. A plain Resource writes no file.

## animations

[Model](model.md#animations) · Optional `Array<Ref<Animation>>`.
List clips in export order. Omitting this property gives a static model.

## tracks

[Animation](animation.md#tracks) · Required `Array<Ref<Track>>`. List one or more named tracks to play together.

## target

[Track](track.md#target) · Required `Ref<Object>`. Name the shape or spatial group to animate.

## parameter

[Track](track.md#parameter) · Required [String](types.md#strings). Quote a local transform component such as `"rotation_y"`.

## keys

[Track](track.md#keys) · Required `Array<Array<Any>>`. Supply `[time, value]` keys in increasing seconds.
Before the last key, an optional third string selects the outgoing interpolation.

## width

[Texture](texture.md#width) · Int from 1 through 4096. Defaults to 512 pixels.

[Box](box.md#width), [Prism](prism.md#width) and [Plane](plane.md#width) · Required [Float](types.md#numeric-types).
Full length along local X in meters. Must be positive.

## height

[Texture](texture.md#height) · Int from 1 through 4096. Defaults to 512 pixels.

For shapes, this is a required [Float](types.md#numeric-types). Measure along local Y in meters before scaling.

| Class | What to measure |
| --- | --- |
| [Box](box.md#height) | Distance between the bottom and top faces, greater than zero. |
| [Prism](prism.md#height) | Distance from the base to the ridge, greater than zero. |
| [ExtrudedPolygon](extruded-polygon.md#height) | Full thickness, greater than zero. |
| [Cylinder](cylinder.md#height) | Distance between the ends, greater than zero. A pointed end counts. |
| [Capsule](capsule.md#height) | Tip to tip, including both hemispheres. At least twice the radius. |

For a [vertical plane](plane.md#facing-direction), set `depth` and rotate around X.

## depth

[Box](box.md#depth), [Prism](prism.md#depth) and [Plane](plane.md#depth) · Required [Float](types.md#numeric-types).
Full length along local Z in meters. Must be positive.

## left_to_right

[Prism](prism.md#left_to_right) · [Float](types.md#numeric-types) · Default `0.5` · Range `0` through `1`.
Position of the ridge as a fraction of the base width, measured from the left edge.

## points

[ExtrudedPolygon](extruded-polygon.md#points) · Required [`Array<Array<Float>>`](types.md#arrays).
List at least three local `[x, z]` pairs in meters in perimeter order. The outline closes automatically.

## radius

[Sphere](sphere.md#radius) and [Capsule](capsule.md#radius) · Required [Float](types.md#numeric-types).
Positive radius in meters. On a capsule it sets the radius of both ends and the straight middle.

## radius_top

[Cylinder](cylinder.md#radius_top) · Required [Float](types.md#numeric-types).
Radius at the local +Y end in meters. Use zero for an upward point and a positive bottom radius.

## radius_bottom

[Cylinder](cylinder.md#radius_bottom) · Required [Float](types.md#numeric-types).
Radius at the local −Y end in meters. Use zero for a downward point and a positive top radius.

## radius_inner

[Torus](torus.md#radius_inner) · Required [Float](types.md#numeric-types).
Positive distance in meters from the center to the inside of the tube.

## radius_outer

[Torus](torus.md#radius_outer) · Required [Float](types.md#numeric-types).
Distance in meters from the center to the outside of the tube. Must exceed [`radius_inner`](#radius_inner).

## segments

[Int](types.md#numeric-types) · Default `32` · Range `3` through `256`.
Use a whole number such as `8`. See [why `8.0` fails](values.md#segments).

| Class | What changes |
| --- | --- |
| [Cylinder](cylinder.md#segments) | Number of sides around the shape. |
| [Sphere](sphere.md#segments) | Divisions around the equator. More segments also increase detail toward the poles. |
| [Capsule](capsule.md#segments) | Divisions around the middle and both ends. The ends follow the sphere's rule. |
| [Torus](torus.md#segments) | Divisions around the hole. The tube uses half as many, rounded up to a multiple of four. |

## smooth_faces

[Bool](types.md#booleans) · Default `true`. Applies to
[Sphere](sphere.md#smooth_faces), [Capsule](capsule.md#smooth_faces),
[Cylinder](cylinder.md#smooth_faces) and [Torus](torus.md#smooth_faces).

Set `smooth_faces: false` to give each triangle a single surface normal.
Cylinder caps always stay flat. Both modes keep the same outline, triangle
count and [UV layout](uv.md#round-shapes). Compare these two columns
under the same light.

```puppet
Spatial columns {
    Cylinder round {
        radius_top: 1 radius_bottom: 1 height: 3
        segments: 6 position_x: -1.5
    }
    Cylinder faceted {
        radius_top: 1 radius_bottom: 1 height: 3
        segments: 6 position_x: 1.5 smooth_faces: false
    }
}
Model { input: columns output: "columns.glb" }
```

<a id="position_y"></a><a id="position_z"></a>

## position_x, position_y, position_z {#position_x}

[Spatial](spatial.md#position) · Spatial groups and shapes · [Float](types.md#numeric-types) · Default `0` per axis.
Local origin in parent coordinates, in meters (world coordinates for roots). See [placing a shape on a surface](transforms.md#placing-a-shape-on-a-surface).

<a id="rotation_y"></a><a id="rotation_z"></a>

## rotation_x, rotation_y, rotation_z {#rotation_x}

[Spatial](spatial.md#rotation) · Spatial groups and shapes · [Float](types.md#numeric-types) · Default `0` per axis.
Turn about the local origin in degrees. Combined rotations follow [local Y, then X, then Z](transforms.md#rotation-order).

<a id="scale_y"></a><a id="scale_z"></a>

## scale_x, scale_y, scale_z {#scale_x}

[Spatial](spatial.md#scale) · Spatial groups and shapes · [Float](types.md#numeric-types) · Default `1` per axis.
Positive multipliers along local axes. Scaling happens [before rotation](transforms.md#transform-order).

## material

[Box](box.md#material), [Capsule](capsule.md#material), [Cylinder](cylinder.md#material), [ExtrudedPolygon](extruded-polygon.md#material), [Plane](plane.md#material), [Prism](prism.md#material), [Sphere](sphere.md#material), [Torus](torus.md#material) · Optional [`Ref<Material>`](types.md#references).
Use the name of a material declared anywhere in the file.
Omit it to use the shared [default material](material.md#default-material).

## albedo_color

[Material](material.md#albedo_color) · [Color](types.md#colors) · Default `#FFFFFF`.
Opaque sRGB surface color. For example, `#27AE83` gives a green surface.

## metallic

[Material](material.md#metallic) · [Float](types.md#numeric-types) · Default `0` or `1` with a metallic map · Range `0` through `1`.
Use `0` for a nonmetal such as plastic and `1` for bare metal.

## roughness

[Material](material.md#roughness) · [Float](types.md#numeric-types) · Default `1` · Range `0` through `1`.
Lower values give sharper reflections. Higher values blur them.

All three image paths can refer to [generated PNGs](material.md#generate-a-map-in-the-same-file)
or external images.

## albedo_texture

[Material](material.md#albedo_texture) · Optional [String](types.md#strings).
Path to an sRGB PNG or JPEG tinted by [`albedo_color`](#albedo_color).

## metallic_texture

[Material](material.md#metallic_texture) · Optional [String](types.md#strings).
Path to a linear metal mask multiplied by [`metallic`](#metallic).

## roughness_texture

[Material](material.md#roughness_texture) · Optional [String](types.md#strings).
Path to a linear map multiplied by [`roughness`](#roughness). Match the dimensions
of [`metallic_texture`](#metallic_texture) when using both.
