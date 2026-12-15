# puppet-gltf

`write_glb(&scene, writer)` takes a validated `Scene<Mesh>` and any
`std::io::Write` destination. It returns `Result<(), puppet_gltf::ExportError>`.

| Variant | Meaning |
| --- | --- |
| `Encode(gltf::Error)` | The glTF library failed to encode the model. |
| `Texture(String)` | A required image is missing or a texture cannot be packed or encoded. |
| `SizeLimit` | The padded GLB length exceeds `u32::MAX`. |
| `Write(std::io::Error)` | The supplied writer failed. It may have received partial data. |

`Error::source` exposes the underlying library or writer error when present.
The caller supplies path context and chooses how to report failures.
The Puppet CLI groups `Encode`, `Texture` and `SizeLimit` under `P007` and reports
`Write` as a file error (`P006`).

Each call writes one model. The single default glTF 2.0 scene lists only the root nodes in source order.
The exporter allocates all nodes before translating child links to glTF
indices. A node keeps its optional name and local transform. An empty
group has no mesh or material. Each geometry node references one mesh
with one indexed triangle primitive. Translation uses meters and scale
uses positive local factors. The exporter converts XYZ angles in degrees to
a unit quaternion in XYZW order using the intrinsic product `q_y * q_x * q_z`.
It reduces each angle modulo 360 degrees before converting to radians and
passes the angles in Y, X, Z order to `glam::DQuat::from_euler`. Only the
result is narrowed to single precision.
The node applies scale, rotation and translation in that order. Vertex data,
normals and accessor bounds stay in local space. The exporter writes each
component of the scene's `Vec3` and `Vec2` attributes as a little-endian
`f32`, independently of the in-memory vector layout. The exporter consumes only
meshed geometry, materials, node metadata and animation channels. It has no knowledge of Puppet block types.

## Document and buffer layout

The internal `GltfBuilder` owns a `gltf::json::Root` and one embedded binary
buffer. It links objects with typed indices returned by `Root::push`. The
`names` feature preserves node names. Position and animation time accessor
`min` and `max` bounds require JSON values. The builder computes position
bounds with `rstar::AABB` over the local vertices. Ordered animation keys
supply their first and last times directly.

The [material encoder](../../crates/puppet-gltf/src/builder/material.rs)
uses `palette` to normalize sRGB channels and decode them in `f64` before
rounding to `f32` for the linear `baseColorFactor`. It sets
alpha to one and copies `metallic` and `roughness` directly into
`metallicFactor` and `roughnessFactor`. The builder preserves material names
and maps scene IDs to typed glTF indices. Every primitive carries
`TEXCOORD_0` and a material index. The shared unnamed material uses Puppet's
metallic factor of zero even though glTF defaults to one.

## Textures

Use `Textures::load(analysis.material_textures(), read)` before consuming
the analysis. The callback supplies bytes for each distinct path and owns
all file access. The loader decodes PNG and JPEG to RGB8 and validates
matching dimensions for paired scalar maps. The CLI reports loading failures
as `P006`. Call `write_glb_with_textures(&scene, &textures, writer)` after
meshing. The two-argument `write_glb` uses an empty texture set and fails
if any exported material requires images.

For a mix of generated and external maps, call `Textures::prepare` with
the same iterator. Resolve each name to `TextureInput::Encoded(bytes)` or
`TextureInput::Pending { width, height }`. The latter declares nonzero
dimensions without allocating pixels. Both variants participate in the
same scalar size checks. Before export, call `textures.supply(name, pixels)`
once per pending path with an `Arc<image::RgbImage>`. Aliases can share a
buffer. A size mismatch leaves the slot pending. Exporting a scene that
uses a pending map fails before the first write.

The [texture encoder](../../crates/puppet-gltf/src/builder/texture.rs)
calls `puppet_texture::write_png` for both albedo and packed scalar maps.
It embeds RGB PNGs in aligned, targetless buffer views and uses the default
sampler on `TEXCOORD_0`. Albedo retains sRGB samples and ignores alpha.
Linear scalar maps contribute their red samples to the green (roughness)
and blue (metallic) channels of a combined image. Missing channels use 255
to preserve their factors. The builder shares each albedo path and each
ordered pair of scalar paths across materials. Unused images stay out of
the GLB.

## Animation and geometry

The [animation encoder](../../crates/puppet-gltf/src/builder/animation.rs)
writes one animation per source list with its optional name. Each channel
has a local sampler index and targets a node's translation, rotation or
scale. Each LINEAR sampler uses two aligned views without GPU targets.
Input is SCALAR Float seconds with min/max. Output is VEC3 for translation
and scale, or VEC4 for unit XYZW quaternions. Adjacent quaternion signs are
chosen for continuity. Puppet supplies intermediate Euler samples for turns
and simultaneous axes. The viewer interpolates the quaternion arcs.

Each mesh contributes four tightly packed, little-endian streams in order.
Each stream has a separate buffer view with a four-byte-aligned offset.

| Stream | Accessor | Buffer target |
| --- | --- | --- |
| Local positions | `VEC3` of `f32` | `ARRAY_BUFFER` |
| Normals | `VEC3` of `f32` | `ARRAY_BUFFER` |
| Texture coordinates (`TEXCOORD_0`) | `VEC2` of `f32` | `ARRAY_BUFFER` |
| Triangle indices | `SCALAR` of `u32` | `ELEMENT_ARRAY_BUFFER` |

`write_glb` serializes the root and checks the padded GLB length against the
32-bit container limit before calling `gltf::binary::Glb::to_writer`. The caller
handles output errors and publishes the file.

Run `cargo test -p puppet-gltf` to check round trips, buffer layout, size limits,
and write failures. See [development](../development.md#validating-glb-output)
for independent validation.
