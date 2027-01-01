-- The black dragon: she comes on and does not give way. Teeth for whoever stands before her, the
-- tail for whoever is beside or behind her, fire for whoever stands still. `me.foe` is what she sees
-- of whom she fights.
local keys = { bite="left", breath="right", sweep="1", gust="2", ["take off"]="space", land="space", dive="3" }
-- What she shows first in each phase.
local new = { "breath", "gust", "take off" }
local phase = nil
-- Whether she wants to land on them in this flight.
local over = nil

local function can(move)
    return table.find(me.available, move) ~= nil
end
local function choose()
    local foe = me.foe or {}
    -- In the air she dives, or she comes right over them and lets herself down. A dive needs room.
    if can("land") then return "land" end
    if can("dive") then
        if over == nil then over = math.random() < 0.35 end
        return not over and (foe.far or 9) > 3 and "dive" or nil
    end
    if can("bite") or can("sweep") or can("gust") then over = nil end
    if phase ~= me.phase then
        if can(new[me.phase]) then
            phase = me.phase
            return new[phase]
        end
    end
    -- Only her wings take her up to them.
    if foe.above and can("take off") then return "take off" end
    if can("sweep") and (foe.behind or not can("bite")) then return "sweep" end
    -- In the middle of a string.
    if (me.string or 0) > 0 then return can("bite") and "bite" or nil end
    local close = me.close or 0
    if close >= 3 and can("take off") then return "take off" end
    if close >= 2 and can("gust") and math.random() < 0.5 then return "gust" end
    local still = foe.casting or foe.healing or foe.standing or foe.tired
    if still and can("breath") and ((foe.far or 0) > 2 or math.random() < 0.15) then return "breath" end
    -- Nobody shoots at her from afar for long.
    local shoots = foe.casting or (foe.far or 0) > 5
    if shoots and (foe.far or 0) > 3 and can("take off") and math.random() < 0.15 then return "take off" end
    -- Who keeps moving gets fire too, only seldom.
    if can("breath") and math.random() < 0.08 then return "breath" end
    -- Badly hurt she does not stay on the ground for long.
    if me.phase == 3 and can("take off") and math.random() < 0.1 then return "take off" end
    if can("bite") then return "bite" end
    -- From her distance, now and then.
    local roll = math.random()
    if roll < 0.2 and can("take off") then return "take off" end
    if roll < 0.4 and can("gust") then return "gust" end
    if roll < 0.6 and can("breath") then return "breath" end
    return nil
end

while true do
    local move = choose()
    if move then
        press(keys[move])
    end
    wait(0)
end
