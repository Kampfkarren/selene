local value = 1
export local value = 2

const constant = 1
export const constant = 2

local function callback() end
export function callback() end

export local exportedLocal = 1
export function exportedFunction()
	local exportedLocal = 2
	print(exportedLocal)
end

export const notShadowed = 1
