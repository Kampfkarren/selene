-- Exported, not reported
export local exportedLocal = 1
export local exportedA, exportedB = 1, 2

export const exportedConst = 1
export const exportedConstTable = {}

export function exportedFunction(usedParameter, unusedParameter)
	local unusedInsideExport = 1
	print(usedParameter)
end

@native
export function exportedNativeFunction()
	local alsoUnusedInsideExport = 1
end

-- Not exported, reported
local unusedLocal = 1
const unusedConst = 1
local function unusedLocalFunction() end
const function unusedConstFunction() end

-- Used by an export
local helper = 1
export local usesHelper = helper

-- Exports can be referenced in the module
export function recursive(n)
	return recursive(n - 1) + exportedLocal
end
