-- Valid
io.stderr:write("hello\n")
io.stdout:write("a", 1, "b")
io.stdout:flush()
io.stdout:setvbuf("no")
io.stdout:setvbuf("full", 1024)
io.stdin:read()
io.stdin:read("*l")
io.stdin:read("*n", "*l")
io.stdin:seek()
io.stdin:seek("set", 0)
io.stdin:close()

for line in io.stdin:lines() do
	print(line)
end

local handle = io.stderr
handle:write("hello\n")

-- Invalid
io.stderr:writ("hello\n")
io.stderr.write("hello\n")
io.stdout:setvbuf("none")
io.stdout:seek(0)
io.stdout = nil
