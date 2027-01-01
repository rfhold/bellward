-- The spider queen: never still. She comes in from the side for one stab, goes up her thread when
-- they press her, and comes down on somebody else. `me.foe` is what she sees of whom she fights.
local keys = { ["leg stab"]="left", ["field of webs"]="right", climb="space", drop="space", ["poison spray"]="1", eggs="2", ["call the brood"]="3" }
-- What she shows first in each phase.
local new = { "field of webs", "poison spray", "eggs" }
local phase = nil

local function can(move)
    return table.find(me.available, move) ~= nil
end
local function choose()
    local foe = me.foe or {}
    if can("drop") then return "drop" end
    if phase ~= me.phase then
        if can(new[me.phase]) then
            phase = me.phase
            return new[phase]
        end
    end
    -- In the middle of a string.
    if (me.string or 0) > 0 then return can("leg stab") and "leg stab" or nil end
    local close = me.close or 0
    if close >= 2 and can("climb") then return "climb" end
    if close >= 2 and can("poison spray") then return "poison spray" end
    -- A web for whoever runs, heals or casts. She is there before it tears.
    local busy = foe.casting or foe.healing or not foe.standing
    if busy and (foe.far or 0) > 1.5 and can("field of webs") then return "field of webs" end
    -- Now and then out of the reach of a single one too.
    if close >= 1 and can("climb") and math.random() < 0.08 then return "climb" end
    if can("leg stab") then return "leg stab" end
    -- From her distance, now and then.
    local roll = math.random()
    if roll < 0.2 and can("eggs") then return "eggs" end
    if roll < 0.35 and can("call the brood") then return "call the brood" end
    if roll < 0.5 and foe.standing and can("poison spray") then return "poison spray" end
    if roll < 0.6 and can("climb") then return "climb" end
    if roll < 0.75 and can("field of webs") then return "field of webs" end
    return nil
end

while true do
    local move = choose()
    if move then
        press(keys[move])
    end
    wait(0)
end
