-- Only calls itself, so it's unused
local function recurse()
	recurse()
end

-- Refers to itself in a nested function, still unused
local function nested()
	return function()
		return nested()
	end
end

-- Calls itself and is called from outside, so it's used
local function countdown(n)
	if n > 0 then
		countdown(n - 1)
	end
end

countdown(3)

-- A different variable with the same name inside the body
local function shadowed()
	local shadowed = 1
	print(shadowed)
end

shadowed()
