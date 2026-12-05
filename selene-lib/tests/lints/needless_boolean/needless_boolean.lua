-- Lints
local _ = if x == y then true else false
local _ = if x ~= y then false else true
local _ = if x < y then true else false
local _ = if x >= y then false else true
local _ = if not x then true else false
local _ = if not x then false else true
local _ = if x == 1 and y == 2 then true else false
local _ = if x == 1 or not y then false else true
local _ = if true then true else false

-- Parentheses
local _ = if (x == y) then true else false
local _ = if (x == y) then false else true
local _ = if x <= y then (true) else (false)
local _ = if ((x > y)) then false else true

-- Nested inside other expressions
print(if x == y then true else false)
local _ = if (if x == y then false else true) then 1 else 2

-- Doesn't lint: the condition might not be a boolean
local _ = if x then true else false
local _ = if x then false else true
local _ = if stdlib.returnsBool() then true else false
local _ = if x.y then true else false
local _ = if x and y == 1 then true else false
local _ = if x == 1 or y then false else true
local _ = if x :: boolean then true else false

-- Doesn't lint: not returning a boolean pair
local _ = if x == y then true else true
local _ = if x == y then false else false
local _ = if x == y then 1 else 0
local _ = if x == y then true else nil

-- Doesn't lint: elseif
local _ = if x == y then true elseif x == z then true else false
local _ = if x == y then true elseif x == z then false else false

-- Doesn't lint: condition binding
local _ = if local equal = x == y then true else false

-- Operands of other operators keep their parentheses
local _ = not if x == y then true else false
local _ = a == if x < y then true else false
local _ = a .. if x == y then true else false
local _ = -if x == y then false else true
local _ = #if x == y then true else false
local _ = a and if x == y then false else true

-- Negating a not
local _ = if not (x == y) then false else true
local _ = if not not x then false else true
local _ = if not (x == y and not z) then false else true
