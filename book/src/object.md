# Object

**Abstract class** · Root of the hierarchy · Extended by [`Spatial`](spatial.md)

`Object` is the base class of every object in a Puppet model. Each block
creates a separate object, even when two blocks have identical properties.

## Reading the class tree

The sidebar shows which classes inherit from others. Each subclass
accepts all the properties of its parent. For example,
[`Spatial`](spatial.md#position) defines `position`,
[`Primitive`](primitive.md) inherits it and [`Box`](box.md) adds `width`,
`height` and `depth`. You can set all four properties in one `Box` block.

Only **concrete** classes can start a block. Currently that means `Box`.
Using an **abstract** class such as `Object` in a model or nesting one
block inside another produces [`P003`](errors.md#p003).

## Properties

`Object` defines no properties and allows no child blocks. An optional
[name](syntax.md#names) goes after the class name, outside the braces.
Each name must be unique in the file.

## Example

```puppet
Box left  { width: 1 height: 1 depth: 1 position: [-1, 0, 0] }
Box right { width: 1 height: 1 depth: 1 position: [1, 0, 0] }
```

The exported model has two nodes named `left` and `right`. Omitting both
names still produces two nodes.
