# Objects, names and references

Each block creates a distinct object. Two identical `Sphere` blocks produce
two shapes, even if both are unnamed and occupy the same space.

## Classes and objects

A class defines the properties an object accepts. Each [block](syntax.md#block-reference)
creates an instance of a [built-in class](reference.md#built-in-classes).
You cannot define new classes in a model.

A [class](object.md#reading-the-class-tree) can inherit properties.
For example, [Sphere](sphere.md) defines `radius` and `material` and inherits
`position_x` from [Spatial](spatial.md). Write all three on the sphere.

[Nesting blocks](syntax.md#nesting) groups individual objects. It never
fills a property or makes one object inherit another object's property
values. A spatial parent sets the [coordinate system](transforms.md#local-and-world-axes)
for its descendants.

## Scope

An object name is optional. Named objects and [constants](constants.md) share one namespace for the
entire file, including objects in separate branches. A shape and a material
cannot both be called `jade`.
Names are [case-sensitive](syntax.md#names), so `Jade` and `jade` are distinct.

Shapes and `Spatial` groups keep their names in the GLB. Unnamed shapes
and groups also export. An unnamed material can never be referenced, so it
triggers [W001](errors.md#w001) in an otherwise valid model.

## References

A [track](track.md) refers to its target by name. An [animation](animation.md)
lists track names in an array. Both use the same file-wide lookup as
materials and allow forward references. A [Model](model.md) selects named animations to include in its GLB.
Track names serve only to select tracks in the source.

The [`material`](properties.md#material) property takes the name of a
[`Material`](material.md) in the same file. Write the name without quotes.
The declaration can come before or after any of its uses, at any depth.

```puppet
Spatial assembly {
    Sphere left  { radius: 0.5 position_x: -1 material: jade }
    Sphere right { radius: 0.5 position_x:  1 material: jade }

    Object palette { Material jade { albedo_color: #16876D } }
}

Model { input: assembly output: "names.glb" }
```

The GLB contains two shape nodes and one shared material. Changing
`albedo_color` changes both spheres. Moving the material above the spheres
has no effect. Swapping the two spheres changes their order in the GLB.

## Name resolution

Each row changes just one thing in the example above.

| Change | Result |
| --- | --- |
| Remove the name `left` | Both spheres still share `jade`. The first child has no name. |
| Rename `left` to `jade` | [P002](errors.md#p002) · A shape and a material declare the same name. |
| Write `material: Jade` on the first sphere | [P005](errors.md#p005) · No object has that spelling. |
| Write `material: right` on the first sphere | [P005](errors.md#p005) · The name resolves to a sphere. The diagnostic marks both the use and the declaration. |
| Remove both `material` properties | [W001](errors.md#w001) · The unused material stays out of the GLB. Both shapes still export. |
