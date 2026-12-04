local foo = {}
type Foo = typeof(foo)

local bar = {}

local function f(p: number): typeof(p)
	return p
end
f(1)

local y = 1
local z = y :: typeof(y)
print(z)

type Pi = typeof(math.pi)

-- typeof(q) refers to the outer q, so only the inner q is unused
local q = 1
local q: typeof(q) = 2

local v = 1
local w: { x: typeof(v) }? = nil
print(w)
