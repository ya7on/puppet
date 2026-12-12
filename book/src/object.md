# Object

**Abstract class** · Root of the hierarchy

`Object` is the base class of every object in a Puppet model. Each block
creates a separate object, even when two blocks have identical properties.

## Reading the class tree

Each class inherits all the properties of its parent. The **Defined by**
column in each property table links inherited properties to their source.

Only **concrete** classes can start a block.
Using an **abstract** class such as `Object` in a model or nesting one
block inside another produces [`P003`](errors.md#p003).

## Properties

`Object` defines no properties and allows no child blocks. An optional
[name](syntax.md#names) goes after the class name, outside the braces.
Each name must be unique in the file.

## Example

```puppet
Box left  { width: 1 height: 1 depth: 1 position_x: -1 }
Box right { width: 1 height: 1 depth: 1 position_x: 1 }
```

The exported model has two nodes named `left` and `right`. Omitting both
names still produces two nodes.
