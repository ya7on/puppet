# Files and blocks

<a id="language-syntax"></a>

A `.puppet` file describes one or more models or textures in UTF-8 text. Each block declares one
[object](names.md). Blocks can appear at the top level or inside other blocks.
[Constants](constants.md) are top-level declarations.

```puppet
Spatial assembly {
    Sphere ball {
        radius: 0.25
        position_y: 0.25  // Rest the ball on the floor.
    }
    Plane floor { width: 3 depth: 3 }
}

Model { input: assembly output: "syntax.glb" }
```

## Block reference

In `Sphere ball { radius: 0.25 }`, `Sphere` selects the class, `ball` names
the object, and `radius: 0.25` sets one property. Only the name is optional
in this example.

| Part | Rule |
| --- | --- |
| Class | Use a built-in class, spelled exactly as shown below. |
| Name | If present, put it between the class and the opening brace. |
| Body | Enclose properties and child blocks in `{` and `}`. Keep the braces even for an empty body such as `Material paint {}`. |
| Property | Write `name: value` once per [property](values.md), in any order. |

A model needs at least one shape. Choose a [`Box`](box.md), [`Prism`](prism.md), [`Plane`](plane.md),
[`Cylinder`](cylinder.md), [`Sphere`](sphere.md), [`Capsule`](capsule.md), [`Torus`](torus.md)
or [`ExtrudedPolygon`](extruded-polygon.md).
Optional [`Material` blocks](material.md#properties) set color, metallic and
roughness values and [texture paths](material.md#texture-files). A file with neither a [Model](model.md) nor a [Texture](texture.md) gives
[P004](errors.md#p004).

## Nesting

Any block can contain blocks of any built-in class. Properties and child blocks
can appear in any order. Each block keeps its own properties. Together,
blocks, arrays and parentheses can nest up to 32 levels, counting the outermost block
as level 1. Exceeding the limit gives [P001](errors.md#p001).

```puppet
Box base {
    width: 2
    Sphere ball { radius: 0.5 position_y: 1 }
    height: 1
    depth: 2
}

Model { input: base output: "syntax.glb" }
```

The sphere's position is relative to the center of the box.
See [local and world axes](transforms.md#local-and-world-axes).

## Names

Class, object, constant and property names are case-sensitive. Start a name with
an ASCII letter or `_`. Continue with ASCII letters, digits or underscores.
For example, `leg_2` and `_support` are valid. Names cannot start with a
digit or contain spaces or hyphens.

Object and constant names must be unique [across the file](names.md#scope).
Property names belong to individual blocks.

## Whitespace and comments

Separate a class from its name and a value from the next property with
whitespace or a comment. Braces and colons can touch adjacent tokens.
Line breaks and indentation have no effect on grouping.

```puppet
Box part{width:1 height:1 depth:1}

Model { input: part output: "syntax.glb" }
```

A `//` comment starts anywhere between tokens and ends at the next line
break or the end of the file. Unicode line and paragraph separators also
end a comment. Use commas only between [array elements](types.md#arrays).
Commas between properties and semicolons produce [P001](errors.md#p001).

## Grammar

The grammar shows the form of a model. The class determines which
[properties](properties.md) it accepts and which values they can take.

```text
model    = (block | constant)+
constant = "const" name "=" expression
block    = class name? "{" item* "}"
item     = property | block
class    = "Object" | "Spatial" | "Box" | "Prism" | "Plane" | "Cylinder" | "Sphere" | "Capsule" | "Torus" | "ExtrudedPolygon" | "Material" | "Animation" | "Track" | "Model"
property = name ":" value
value    = expression | color | string | array
expression = product (("+" | "-") product)*
product  = unary (("*" | "/") unary)*
unary    = "-"* (number | name | "(" expression ")")
string   = double-quote character* double-quote
array    = "[" (value ("," value)*)? "]"
name     = [A-Za-z_][A-Za-z0-9_]*
number   = [0-9]+ ("." [0-9]+)?
color    = "#" hex hex hex hex hex hex
hex      = [0-9a-fA-F]
```

The spellings `true` and `false` match `name` and act as [booleans](types.md#booleans) in Bool properties.
See [strings](types.md#strings) for characters and escapes. Quoted text in the grammar is literal. Unquoted brackets match one character in a range.
`|` separates alternatives, `?` means optional, `*` means zero or more,
and `+` means one or more. Whitespace and comments are omitted.
