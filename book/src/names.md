# Objects, names and references

Each block creates a distinct object. Two identical `Sphere` blocks produce
two shapes, even if both are unnamed and occupy the same space.

## Classes and objects

A class defines the properties an object accepts. Each [block](syntax.md#block-reference)
creates an instance of a [built-in concrete class](reference.md#built-in-classes).
You cannot define new classes in a model.

Abstract classes group the properties their descendants share.
Using an abstract class as a block gives
[P003](errors.md#p003).

For example, [`Sphere`](sphere.md) defines `radius` and inherits `material`
from [`Primitive`](primitive.md) and `position_x` from [`Spatial`](spatial.md).
Write all three properties in the same block.
The [class tree](object.md#reading-the-class-tree) describes inheritance.
Every object in the file stands on its own, with no parent or child blocks.

## Scope

An object name is optional. All named objects share one namespace for the
entire file. A shape and a material cannot both be called `jade`.
Names are [case-sensitive](syntax.md#names), so `Jade` and `jade` are distinct.

A shape's name becomes its node name in the GLB. You can omit it and still
export the shape. An unnamed material can never be referenced, so it
triggers [W001](errors.md#w001) in an otherwise valid model.

## References

The [`material`](properties.md#material) property takes the name of a
[`Material`](material.md) in the same file. Write the name without quotes.
The declaration can come before or after any of its uses.

```puppet
Sphere left  { radius: 0.5 position_x: -1 material: jade }
Sphere right { radius: 0.5 position_x:  1 material: jade }

Material jade { albedo_color: #16876D }
```

The GLB contains two shape nodes and one shared material. Changing
`albedo_color` changes both spheres. Moving the material above the spheres
has no effect. Swapping the two spheres changes their order in the GLB.

## Name resolution

Each row changes just one thing in the example above.

| Change | Result |
| --- | --- |
| Remove the name `left` | Both spheres still share `jade`. The first node has no name. |
| Rename `left` to `jade` | [P002](errors.md#p002) · A shape and a material declare the same name. |
| Write `material: Jade` on the first sphere | [P005](errors.md#p005) · No object has that spelling. |
| Write `material: right` on the first sphere | [P005](errors.md#p005) · The name resolves to a sphere. The diagnostic marks both the use and the declaration. |
| Remove both `material` properties | [W001](errors.md#w001) · The unused material stays out of the GLB. Both shapes still export. |
