local keys = { club="left", ["throw ice"]="right", ["ground slam"]="space", roar="1", charge="2", ["stone skin"]="3" }
local order = {
    {"club", "throw ice"},
    {"ground slam", "roar", "club", "throw ice"},
    {"charge", "stone skin", "ground slam", "roar", "club", "throw ice"},
}
local used, phase, turn = {}, nil, 0
while true do
    if phase ~= me.phase then
        used, phase = {}, me.phase
    end
    local nextMove = nil
    for _, move in order[phase] do
        if table.find(me.available, move) and (not nextMove or (used[move] or -1) < (used[nextMove] or -1)) then
            nextMove = move
        end
    end
    if nextMove then
        press(keys[nextMove])
        turn += 1
        used[nextMove] = turn
    end
    wait(0)
end
