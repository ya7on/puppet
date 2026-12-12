# puppet-gltf

`write_glb(&scene, writer)` takes a validated `Scene<Mesh>` and any
`std::io::Write` destination. It returns `Result<(), gltf::Error>`.

The default glTF 2.0 scene contains one root node per input mesh, in source order.
Each node keeps its optional name and translation. The exporter stores local
positions, flat normals, and triangle indices in one embedded buffer. Position
accessors include local bounds. Each accessor has its own aligned buffer view.

The writer checks the padded GLB length against the 32-bit container limit.
The caller is responsible for handling output errors and publishing the file.

Run `cargo test -p puppet-gltf` to check binary round trips and write failures.
