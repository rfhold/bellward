-- A guard. The game writes `cfg` above this: name, posts, looks, hello, guards, folk.
-- It steps in only against whoever it saw strike first. A red mark alone is no reason.
local greeted = {}

local function fresh(b)
	return b and view.time - b.last < FORGET
end
local function against(who, line)
	wanted[who.name] = view.time
	if not foe then
		foe = who.name
		say(line)
		call_out("attack", who)
	end
end
local function saw(by, victim)
	if by and by.animal and victim == me then
		pest = pest or by
	end
	if not by or not victim or by == me or by.animal or victim.animal or by.down then
		return
	elseif cfg.guards[by.name] or distance(home, victim) > LEASH then
		return
	end
	-- They agreed to it at the Oath Ring.
	if view.duel and table.find(view.duel.names, by.name) then
		return
	end
	-- Whoever hits back is not the one who began.
	local before = hits[victim.name] and hits[victim.name][by.name]
	if before and view.time - before < FORGET then
		return
	end
	hits[by.name] = hits[by.name] or {}
	hits[by.name][victim.name] = view.time
	local b = blows[by.name]
	if not fresh(b) or b.on ~= victim.name then
		b = { on = victim.name, first = view.time, last = view.time }
		blows[by.name] = b
	end
	b.last = view.time
	if victim == me or cfg.folk[victim.name] then
		against(by, "You were told, " .. by.name .. "!")
	elseif victim.down then
		against(by, "Murder! Take " .. by.name .. "!")
	elseif not b.warned then
		b.warned = view.time
		say("Stop that, " .. by.name .. "! Once more and I step in.")
	elseif view.time - b.warned > 1.5 then
		against(by, "Enough, " .. by.name .. "!")
	end
end
on("hurt", function(e) saw(e.by, me) end)
on("other_hurt", function(e) saw(e.by, e.who) end)
on("said", function(e)
	-- Only the watch can call the watch.
	if e.word == "attack" and e.by and cfg.guards[e.by.name] and e.who and not e.who.animal
		and not cfg.guards[e.who.name] and distance(home, e.who) < LEASH then
		wanted[e.who.name] = view.time
		foe = foe or e.who.name
	end
end)

local at, since = 1, 0
while true do
	if me.ghost then
		wait(2)
	elseif foe then
		fight()
	elseif pest then
		hunt()
	elseif distance(posts[at]) > 1 then
		go_to(posts[at], { near = 0.6, within = 4 })
	else
		if since == 0 then
			since = view.time
		end
		local near = nearest("person", 5, function(p)
			return not cfg.folk[p.name] and not p.ghost
		end)
		if near then
			face(near)
			local seen = greeted[near.name]
			if not seen or view.time - seen > 1800 then
				greeted[near.name] = view.time
				say(cfg.hello)
			end
		elseif at == 1 then
			face(LOOKS)
		end
		if #posts > 1 and view.time - since > 25 then
			at, since = at % #posts + 1, 0
		end
		wait(0.5)
	end
end
