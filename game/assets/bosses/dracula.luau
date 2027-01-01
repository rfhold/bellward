-- Dracula: a duelist. He waits for a mistake and is very fast then. He is asked when he is about to
-- do something, and presses a key, or nothing if he wants to come closer first. `me.foe` is what he
-- sees of whom he fights.
local keys = { claw="left", ["second claw"]="left", drink="right", bats="space", mist="1", ["call the dead"]="2", gaze="3" }
-- What he shows first in each phase.
local new = { "drink", "bats", "gaze" }
local phase = nil

local function can(move)
    return table.find(me.available, move) ~= nil
end
local function choose()
    local foe = me.foe or {}
    if phase ~= me.phase then
        phase = me.phase
        if can(new[phase]) then return new[phase] end
    end
    -- In the middle of a string.
    if (me.string or 0) > 0 then return can("second claw") and "second claw" or nil end
    -- Out of the middle of them, or behind whoever casts.
    if (me.close or 0) >= 2 and can("mist") then return "mist" end
    if (foe.casting or foe.healing) and can("mist") then return "mist" end
    if (foe.healing or foe.casting or foe.tired) and can("drink") then return "drink" end
    local thirst = me.health < me.most_health / 2 and 0.5 or 0.3
    if foe.standing and math.random() < thirst and can("drink") then return "drink" end
    if can("claw") then return "claw" end
    -- From his distance, now and then.
    local roll = math.random()
    if roll < 0.15 and can("gaze") then return "gaze" end
    if roll < 0.35 and can("call the dead") then return "call the dead" end
    if roll < 0.5 and can("bats") then return "bats" end
    if roll < 0.6 and can("mist") then return "mist" end
    return nil
end

while true do
    local move = choose()
    if move then
        press(keys[move])
    end
    wait(0)
end
