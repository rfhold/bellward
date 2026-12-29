-- A Warden at the gate of First Bell. The game writes `cfg` above this: name, post, looks, hello, folk.
-- Whoever still learns is safe from it. Anybody else hears one warning in the gate, then its sword.
-- The border itself holds without a Warden, see `sim::bell`.
local GATE = place(240, -25)
local POST, LOOKS = place(cfg.post.x, cfg.post.y), place(cfg.looks.x, cfg.looks.y)
local IN = 3.2 -- metres from the middle of the gate that count as an attempt
local OUT = 7 -- it follows nobody further
local PATIENCE = 4 -- seconds after the warning
local greeted, left, warned = {}, {}, {}

local function once(list, name, seconds)
	if list[name] and view.time - list[name] < seconds then
		return false
	end
	list[name] = view.time
	return true
end
local function look()
	local foe
	for _, p in view.others do
		if not cfg.folk[p.name] and not p.ghost and not p.down then
			local far = distance(GATE, p)
			if p.pupil then
				if far < 5 and once(greeted, p.name, 300) then
					say("Not yet, " .. p.name .. ". Ring the bell first, then the gate is yours.")
				end
			elseif p.at.y < GATE.y - 0.8 then
				-- It has rung the bell and comes from behind the wall.
				left[p.name] = view.time
			elseif left[p.name] and view.time - left[p.name] < 40 then
				if once(greeted, p.name, 300) then
					say("Go well, " .. p.name .. ". The road leads west to the village.")
				end
			elseif far < IN then
				local w = warned[p.name]
				if not w or view.time - w > 60 then
					warned[p.name] = view.time
					say("Back, " .. p.name .. "! Nobody returns to First Bell. I say it once.")
				elseif view.time - w > PATIENCE then
					foe = p
				end
			elseif far < OUT and warned[p.name] and view.time - warned[p.name] > PATIENCE
				and distance(p) < 1.75 and p.doing then
				foe = p
			elseif far < 9 and once(greeted, p.name, 1800) then
				say(cfg.hello)
			end
		end
	end
	return foe
end

while true do
	if me.ghost then
		wait(2)
	else
		local foe = look()
		if foe then
			if distance(foe) < 1.75 then
				stop()
				strike(foe)
				wait(0.3)
			else
				follow(foe, 1.4, { run = true })
				wait(0.1)
			end
		elseif distance(POST) > 0.8 then
			let_go()
			go_to(POST, { near = 0.4, within = 6 })
		else
			let_go()
			face(nearest("person", 6, function(p) return not cfg.folk[p.name] and not p.ghost end) or LOOKS)
			wait(0.3)
		end
	end
end
