# needless_boolean
## What it does
Checks for if expressions that return `true` or `false` based on a condition that is already a boolean.

## Why this is bad
The if expression is redundant, the condition (or its negation) can be used directly.

## Example
```lua
local isEqual = if x == y then true else false
local isDifferent = if x == y then false else true
```

...should be written as...

```lua
local isEqual = x == y
local isDifferent = not (x == y)
```

## Remarks
This lint only applies to Luau, as if expressions are not part of other versions of Lua.

It only fires when the condition is always a boolean: a comparison (`==`, `~=`, `<`, `<=`, `>`, `>=`), a `not` expression, a `true` or `false` literal, or an `and`/`or` whose sides are all of these. Variables and function calls are not linted, since `if x then true else false` is not the same as `x` when `x` can be `nil` or any other value.

If expressions with `elseif` branches are not linted.
