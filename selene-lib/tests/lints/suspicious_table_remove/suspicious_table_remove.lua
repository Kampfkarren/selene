-- Lints
table.remove(t, table.find(t, value))
table.remove(t, (table.find(t, value)))
table.remove(self.items, table.find(self.items, value, 2))
local removed = table.remove(t, table.find(t, value))

local function nested()
	return table.remove(t, table.find(t, value))
end

-- Does not lint
table.remove(t)
table.remove(t, 1)
table.remove(t, table.find(t, value) or 1)
table.remove(t, assert(table.find(t, value)))
table.remove(t, find(t, value))
table.insert(t, table.find(t, value))

local index = table.find(t, value)
if index then
	table.remove(t, index)
end

local function shadowed(table)
	table.remove(t, table.find(t, value))
end
