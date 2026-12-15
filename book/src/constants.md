# Constants and arithmetic

Use a constant when several parts share a dimension or when a position
depends on a size. Write `const name = expression` outside any block.
Use the name without quotes in a [numeric property](types.md#numeric-types),
another definition or a numeric array element.

## Place three reels

Run these commands from the repository root.

```sh
cargo run -- check examples/reels.puppet
cargo run -- bake examples/reels.puppet
```

```puppet
{{#include ../../examples/reels.puppet}}
```

Each cylinder turns 90 degrees around Z so its height spans X. The centers
sit at −0.064, 0 and 0.064 m. The panel is 0.188 m wide and 0.26 m tall.
Its center is 0.174 m above the origin, leaving a 0.004 m gap above the reels.

Change `card_width` to `0.1` and bake again. The side reels move to ±0.104 m
and the panel grows to 0.308 m wide. The gaps stay the same.

## Names and scope

A constant has one numeric value throughout the file. Definitions may
come before or after their uses. Property names stay local to their blocks.
In `height: height`, the second `height` refers to a constant.

Use the [usual spelling rules](syntax.md#names). The words `const`, `true`
and `false` cannot name a constant. Reusing a constant or object name gives
[P002](errors.md#p002), including collisions with nested objects. Constants
create no scene nodes and cannot be animation targets.

Puppet checks every definition, including unused ones. An unknown constant
or a cycle such as `const a = b` and `const b = a` gives [P005](errors.md#p005).
Give one of the constants an independent value to break the cycle.

## Operators

| Priority, highest first | Example | Result |
| --- | --- | --- |
| Parentheses | `(2 + 3) * 4` | `20` |
| Unary minus | `-(2 + 3)` | `-5` |
| Multiplication and division | `2 + 3 * 4` | `14` |
| Addition and subtraction | `8 - 3 - 2` | `3` |

Binary operators of equal priority run from left to right. Spaces around
operators are optional. In an [array](types.md#arrays), `[1 -2]` holds one
value, −1. Write `[1, -2]` for two values. A double slash starts a comment.

## Numeric results

Whole numbers in expressions and constants use [Int](types.md#bounds-and-precision).
A decimal point makes a Float. Addition, subtraction and multiplication
of two Ints return an Int. A Float operand promotes the other operand to
Float. Division always gives a Float, so `1 / 2` gives `0.5` and
`segments: 12 / 2` gives [P005](errors.md#p005). Use `segments: 2 * 3`
for six segments.

Each Float operation rounds to 32 bits. Division by zero, overflow and
nonzero results that round to zero give P005. The property checks its
[constraints](values.md#related-properties) on the final result.
Colors, strings, booleans, arrays and object references cannot be constant
values. A malformed expression gives [P001](errors.md#p001).
