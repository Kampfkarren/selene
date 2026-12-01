local co = coroutine.create(function() end)
coroutine.close(co)
local _ = coroutine.isyieldable(co)

warn("@on")
warn("something ", "went wrong")

collectgarbage("generational")
collectgarbage("incremental", 100, 200, 13)
math.randomseed()

local _ = utf8.len("abc", 1, -1, true)
for _ in string.gmatch("a b", "%a", 2) do
end

warn()
