export function exportedFunction(a, b) end

exportedFunction(1, 2)
exportedFunction(1, 2, 3)

export local exportedLocal = function(a) end

exportedLocal(1)
exportedLocal(1, 2)

local nonExportedLocal = function(a) end

nonExportedLocal(1, 2)
