export function complex(x)
	if x then
		print(1)
	elseif x == 2 then
		print(2)
	end
end

export function simple()
	print(1)
end

export local complexLocal = if _G.a then 1 elseif _G.b then 2 else 3
export const complexConst = if _G.a then 1 else 2

local function containsExports()
	return 1
end
