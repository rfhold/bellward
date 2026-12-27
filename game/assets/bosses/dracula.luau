local keys = { claw="left", drink="right", bats="space", mist="1", ["call the dead"]="2", gaze="3" }
local order = {
    {"drink", "claw"},
    {"bats", "mist", "drink", "claw"},
    {"gaze", "call the dead", "bats", "mist", "drink", "claw"},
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
