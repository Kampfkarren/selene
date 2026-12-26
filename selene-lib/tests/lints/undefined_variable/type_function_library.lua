type function Example(T: type)
    return types.optional(T)
end

export type function Nested(T: type)
    local function wrap()
        return types.optional(T)
    end
    return wrap()
end

print(types)
