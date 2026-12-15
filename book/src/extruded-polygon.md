# ExtrudedPolygon

[Object](object.md) → [Spatial](spatial.md) → **ExtrudedPolygon**

Draw an outline on the local XZ plane and give it thickness along Y.
Puppet closes the sides and fills both ends.

```puppet
ExtrudedPolygon wedge { points: [[0, 0], [2, 0], [0, 1]] height: 0.5 }

Model { input: wedge output: "extruded-polygon.glb" }
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| <a id="points"></a>[`points`](properties.md#points) | [Nested array](types.md#arrays) | At least three local `[x, z]` pairs in meters | Required | `ExtrudedPolygon` |
| <a id="height"></a>[`height`](properties.md#height) | [Float](types.md#numeric-types) | Positive distance between the ends in meters | Required | `ExtrudedPolygon` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `ExtrudedPolygon` |

{{#include inherited.md}}

## An L-shaped step

```puppet
{{#include ../../examples/extruded_polygon.puppet}}
```

Start at the back left corner and follow the perimeter. The turn at
`[1, 1]` cuts a one-meter square out of the front right corner. The last
edge goes back to the first point automatically. You can trace the
outline in either direction.

The ends sit at half the height above and below local Y = 0.
Moving the step up 0.1 m puts its base on the floor. The points keep
their coordinates, so changing `rotation_y` turns this step around
the vertical edge at `[0, 0]`. See [transforms](transforms.md) and
[UV mapping](uv.md#extruded-polygon).

```sh
cargo run -- bake examples/extruded_polygon.puppet
```

## Contour rules

Use one convex or concave outline without holes. Give each point exactly
two numbers. After [rounding](types.md#bounds-and-precision), the outline
must enclose an area. Repeated points, crossing edges, overlapping edges
and edges touching away from a shared endpoint give [P005](errors.md#p005).
Keep each corner once, including the first one.

An edge from `[0, 1]` to `[0, 2]` overlaps an edge from `[0, 4]` to `[0, 0]`
even though they share no endpoints. For intersections between nonadjacent
edges, Puppet marks the start of each edge in the first conflicting pair
in declaration order. The last point starts the closing edge.
