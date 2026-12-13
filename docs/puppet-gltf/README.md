# puppet-gltf

`write_glb(&scene, writer)` takes a validated `Scene<Mesh>` and any
`std::io::Write` destination. It returns `Result<(), puppet_gltf::ExportError>`.

| Variant | Meaning |
| --- | --- |
| `Encode(gltf::Error)` | The glTF library failed to encode the model. |
| `SizeLimit` | The padded GLB length exceeds `u32::MAX`. |
| `Write(std::io::Error)` | The supplied writer failed. It may have received partial data. |

`Error::source` exposes the underlying library or writer error when present.
The caller supplies path context and chooses how to report failures.
The Puppet CLI groups `Encode` and `SizeLimit` under `P007` and reports
`Write` as a file error (`P006`).

The single default glTF 2.0 scene lists only the root nodes in source order.
The exporter allocates all nodes before translating child links to glTF
indices. A node keeps its optional name and local transform. An empty
group has no mesh or material. Each geometry node references one mesh
with one indexed triangle primitive. Translation uses meters and scale
uses positive local factors. The exporter converts XYZ angles in degrees to
a unit quaternion in XYZW order using the intrinsic product `q_y * q_x * q_z`.
The node applies scale, rotation and translation in that order. Vertex data,
normals and accessor bounds stay in local space. The exporter consumes only
meshed geometry, materials, node metadata and animation channels. It has no knowledge of Puppet block types.

## Document and buffer layout

The internal `GltfBuilder` owns a `gltf::json::Root` and one embedded binary
buffer. It links objects with typed indices returned by `Root::push`. The
`names` feature preserves node names. Position and animation time accessor
`min` and `max` bounds require JSON values.

The [material encoder](../../crates/puppet-gltf/src/builder/material.rs)
converts each sRGB channel to a linear value for `baseColorFactor`. It sets
alpha to one and copies `metallic` and `roughness` directly into
`metallicFactor` and `roughnessFactor`. The builder preserves material names
and maps scene IDs to typed glTF indices. Every primitive carries
`TEXCOORD_0` and a material index. The shared unnamed material uses Puppet's
metallic factor of zero even though glTF defaults to one.
The exporter embeds no images or texture samplers.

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
