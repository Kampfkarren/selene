function onlyUpdated(x)
	x += 1
end

function updatedThenRead(x)
	x += 1
	return x
end

function updatesField(x)
	x.y += 1
end

local count = 0
count += 1

local total = 0
total += 1
print(total)

local static = {}
static.y += 1
