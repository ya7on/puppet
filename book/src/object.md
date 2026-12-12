# Object

**Abstract class** · Root of the hierarchy

`Object` is the base class of every object in a Puppet model. Each block
creates a separate object, even when two blocks have identical properties.

## Reading the class tree

Each class inherits all the properties of its parent. The **Defined by**
column in each property table links inherited properties to their source.
Read a class path from left to right. For example, follow the path to a box.

[Object](object.md) → [Spatial](spatial.md) → [Primitive](primitive.md) → [Box](box.md)

| Property on the box | Defined by | What it controls |
| --- | --- | --- |
| [`position_y`](spatial.md#position_y) | Spatial | Center along world Y |
| [`material`](primitive.md#material) | Primitive | Surface material |
| [`height`](box.md#height) | Box | Length along local Y |

Set all three inside a single `Box` block. The diagram in the sidebar shows
how classes inherit properties. The [objects in a file](names.md) are independent.

Only **concrete** classes can start a block.
Using an **abstract** class such as `Object` in a model or nesting one
block inside another produces [`P003`](errors.md#p003).

## Properties

`Object` defines no properties and allows no child blocks. An optional
[name](syntax.md#names) goes after the class name, outside the braces.
Each name must be unique [across the file](names.md#scope).

## Object identity {#example}

```puppet
Box left  { width: 1 height: 1 depth: 1 position_x: -1 }
Box right { width: 1 height: 1 depth: 1 position_x: 1 }
```

The exported model has two nodes named `left` and `right`. Omitting both
names still produces two nodes.
