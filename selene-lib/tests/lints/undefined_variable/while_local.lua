while local item = nextItem() do
	print(item.Name)
end

while const item = nextItem() do
	print(item.Name)
end

print(item)

while local x: number? = getValue() do
	print(x)
end

local value = 1
while local value = value do
	print(value)
end

while local node = getNode(node) do
	print(node)
end
