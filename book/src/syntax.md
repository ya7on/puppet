# Language syntax

A `.puppet` file is a UTF-8 text file with one or more blocks. Each block
describes one part of the model. Of the [built-in classes](object.md),
only [`Box`](box.md) can start a block.

```puppet
// Two posts with a gap between them
Box left_post {
    width: 0.2
    height: 2
    depth: 0.2
    position: [-1, 1, 0]
}

Box right_post {
    position: [1, 1, 0] // Same height, opposite side
    width: 0.2
    height: 2
    depth: 0.2
}
```

## Blocks and properties

- Write the class name, an optional instance name and a body enclosed in `{ }`.
  Put all blocks at the top level. There is no surrounding scene block.
- Inside the braces, write each property as `key: value`. Properties can
  appear in any order. Write each at most once per block.
- Use commas between vector components only. Leave out commas and semicolons
  between properties and between blocks.
- Spaces, indentation and line breaks can separate tokens. A `//` comment
  runs to the next line break or the end of the file. Line breaks include
  LF, CR, CRLF, vertical tab, form feed, next line (U+0085), line separator
  (U+2028) and paragraph separator (U+2029).

A small unnamed box fits on one line.

```puppet
Box { width: 0.1 height: 0.1 depth: 0.1 }
```

## Names

Start a name with an ASCII letter (`A`–`Z`, `a`–`z`) or underscore. After
that, digits are also allowed. Write names without quotes. For instance,
`leg_2` and `_support` work. Replace `2nd-leg` with `leg_2`.

Names must be unique across the file. You can leave any number of boxes
unnamed. Spelling is case-sensitive, so `Left` and `left` are distinct names.
Class names use PascalCase. Write `Box` with a capital B. Write `width`, `height`,
`depth` and `position` in lowercase.

## Numbers and vectors

Each [box dimension](box.md#dimensions) takes one positive number in meters.
The optional `position` takes a vector of **exactly three numbers** in X, Y, Z
order. Enclose it in square brackets and separate the numbers with commas.
A final comma is optional, so `[1, 2, 3,]` and `[1, 2, 3]` mean the same thing.

| To express | Write | Avoid |
| --- | --- | --- |
| An integer | `2` | `+2`, `2.` |
| Half a meter | `0.5` | `.5`, `50cm`, `1/2` |
| A negative coordinate | `-1.25` | `- 1.25` |
| One millimeter | `0.001` | `1e-3` |

Use a decimal point with digits on both sides for fractions. Dimensions and
coordinates accept both `1` and `1.0`. Puppet rounds each number directly to
a [32-bit floating-point value](box.md#limits-and-export).

Leave a space or line break between a number and the next property.
For example, write `width:1 height:2`. Running the two together as
`width:1height:2` produces [P001](errors.md#p001). A comment can start
right after a number.

```puppet
Box{width:1// meters
    height:2 depth:3 position:[0,1,0]}
```

Write literal numbers throughout. You cannot refer to another box, a
variable or a formula in a property value.
