# Object

**Root class**

Use `Object` to group declarations in the source. It has no properties
and creates no GLB node. Any block can contain [child blocks](syntax.md#nesting).
Each child keeps its own properties and [file-wide name](names.md#scope).

```puppet
Object palette {
    Material blue { albedo_color: #2463EB }
}
Object parts {
    Box base { width: 1 height: 1 depth: 1 material: blue }
}

Model { input: base output: "object.glb" }
```

The box uses blue because it sets `material: blue`. Moving the declaration
into `parts` has no effect. Use [Spatial](spatial.md) to move parts together.

## Reading the class tree

Only concrete classes can start blocks. An abstract class can supply inherited properties. Classes inherit the properties
of their parent class. For example, follow the path to a box.

[Object](object.md) → [Spatial](spatial.md) → [Box](box.md)

| Property on the box | Defined by | What it controls |
| --- | --- | --- |
| [`position_y`](spatial.md#position_y) | Spatial | Position along the parent Y axis |
| [`material`](box.md#material) | Box | Surface material |
| [`height`](box.md#height) | Box | Length along local Y |

## Properties

`Object` accepts no properties. An unknown property gives [P003](errors.md#p003).

## Object identity {#example}

```puppet
Spatial assembly {
    Box left  { width: 1 height: 1 depth: 1 position_x: -1 }
    Box right { width: 1 height: 1 depth: 1 position_x: 1 }
}

Model { input: assembly output: "object.glb" }
```

The exported group has two child nodes named `left` and `right`. Omitting both
names still produces two children.
