local keys = { ["leg stab"]="left", ["field of webs"]="right", climb="space", drop="space", ["poison spray"]="1", eggs="2", ["call the brood"]="3" }
local order = {
    {"field of webs", "leg stab"},
    {"drop", "poison spray", "climb", "field of webs", "leg stab"},
    {"drop", "eggs", "call the brood", "poison spray", "climb", "field of webs", "leg stab"},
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
