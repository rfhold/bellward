-- The troll: patient and heavy. He is asked when he is about to do something, and presses a key, or
-- nothing if he wants to come closer first. `me.foe` is what he sees of whom he fights.
local keys = { club="left", backhand="left", ["throw ice"]="right", ["ground slam"]="space", roar="1", charge="2", ["stone skin"]="3" }
-- What he shows first in each phase.
local new = { "club", "ground slam", "charge" }
local phase, turn, used = nil, 0, {}

local function can(move)
    return table.find(me.available, move) ~= nil
end
-- What he has not done for the longest time, so that nobody can count on him.
local function rare()
    local best = nil
    for _, move in me.available do
        if can(move) and (not best or (used[move] or 0) < (used[best] or 0)) then
            best = move
        end
    end
    return best
end
local function choose()
    local foe = me.foe or {}
    if phase ~= me.phase then
        phase = me.phase
        if can(new[phase]) then return new[phase] end
    end
    if foe.behind and can("backhand") then return "backhand" end
    -- In the middle of a string. Nobody is hit through a shield, so he waits until it comes down.
    if (me.string or 0) > 0 then
        return can("club") and (not foe.blocking or math.random() < 0.3) and "club" or nil
    end
    -- Two or more around him.
    local close, around = me.close or 0, me.around or me.close or 0
    if around >= 2 and close >= 1 and can("ground slam") then return "ground slam" end
    if around >= 2 and can("roar") then return "roar" end
    if (foe.healing or foe.swung or foe.tired) and can("charge") then return "charge" end
    if (foe.casting or (foe.far or 0) > 6) and can("throw ice") then return "throw ice" end
    if me.health < me.most_health / 4 and can("stone skin") then return "stone skin" end
    if math.random() < 0.2 then return rare() end
    return can("club") and (not foe.blocking or math.random() < 0.06) and "club" or nil
end

while true do
    local move = choose()
    if move then
        turn += 1
        used[move] = turn
        press(keys[move])
    end
    wait(0)
end
