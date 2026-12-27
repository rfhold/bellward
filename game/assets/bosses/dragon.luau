local keys = { bite="left", breath="right", sweep="1", gust="2", ["take off"]="space", land="space", dive="3" }
local order = {
    {"breath", "bite"},
    {"gust", "sweep", "breath", "bite"},
    {"dive", "land", "take off", "gust", "sweep", "breath", "bite"},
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
