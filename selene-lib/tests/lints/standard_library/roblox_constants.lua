-- Valid
print(CFrame.identity:Inverse())
print(CFrame.identity.Rotation.X)
print(CFrame.identity.LookVector.Unit)
print(CFrame.identity:ToWorldSpace(CFrame.new(), CFrame.new()))
print(Vector2.xAxis:Dot(Vector2.yAxis))
print(Vector2.one.Unit.X)
print(Vector2.zero:FuzzyEq(Vector2.one, 1))

-- Invalid
print(CFrame.identity:NotAMethod())
print(CFrame.identity.Inverse())
CFrame.identity.X = 1
print(Vector2.one:NotAMethod())
print(Vector2.one:Dot())
Vector2.one = Vector2.new()
