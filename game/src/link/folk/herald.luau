-- The herald of the Oath Ring. The game writes `cfg` above this: name, post, looks, hello, folk.
local POST, LOOKS = place(cfg.post.x, cfg.post.y), place(cfg.looks.x, cfg.looks.y)
local greeted = {}
local told -- the phase I called out last

local function call(d)
	local red, blue = d.names[1], d.names[2]
	if d.phase == "called" then
		say(red .. " against " .. blue .. "! Three, two, one ...")
	elseif d.phase == "begun" then
		say("Fight!")
	elseif d.winner then
		say(d.winner .. " wins, and takes both stakes!")
	else
		say("A draw! " .. red .. " and " .. blue .. " keep what is theirs.")
	end
end

while true do
	local d = view.duel
	local phase = d and d.phase
	if me.ghost then
		wait(2)
	elseif phase ~= told then
		told = phase
		if d then
			call(d)
		end
		wait(0.1)
	elseif d then
		face(LOOKS)
		wait(0.1)
	elseif distance(POST) > 0.8 then
		go_to(POST, { near = 0.4, within = 10 })
	else
		local near = nearest("person", 5, function(p)
			return not cfg.folk[p.name] and not p.ghost
		end)
		face(near or LOOKS)
		if near and (not greeted[near.name] or view.time - greeted[near.name] > 1800) then
			greeted[near.name] = view.time
			say(cfg.hello)
		end
		wait(0.2)
	end
end
