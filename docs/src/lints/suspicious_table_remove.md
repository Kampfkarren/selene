# suspicious_table_remove
## What it does
Checks for `table.remove(t, table.find(t, value))`.

## Why this is bad
`table.find` returns `nil` if the value is not in the table. `table.remove(t, nil)` does not do nothing, it removes the last element of the table.

## Example
```lua
table.remove(t, table.find(t, value))
```

...should be written as...

```lua
local index = table.find(t, value)

if index then
    table.remove(t, index)
end
```

## Remarks
This only lints if `table.find` exists in the standard library, such as when using Luau or Roblox.

This also lints if you already checked that the value is in the table. Storing the result of `table.find` avoids searching the table twice.

If the value is always supposed to be in the table, `table.remove(t, assert(table.find(t, value)))` will not lint.
