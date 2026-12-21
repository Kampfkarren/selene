# invalid_lint_filter
## What it does
Checks for [lint filters](../usage/filtering.md) that name a lint that doesn't exist, conflict with each other, or are in the wrong place.

## Why this is bad
The lint you meant to allow or deny might not behave the way you expect.

## Example
```lua
-- There is no lint with this name
-- selene: allow(unused_varaible)
local x = 1

-- These two filters contradict each other
-- selene: allow(unused_variable)
-- selene: deny(unused_variable)
local y = 1

-- Global filters must come before any code
--# selene: allow(unused_variable)
```
