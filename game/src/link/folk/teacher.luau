-- A teacher in First Bell. The game writes `cfg` above this: name, post, looks, hello, says, gifts,
-- folk, and ring with radius for whoever spars. Only pupils get lessons.
local POST, LOOKS = place(cfg.post.x, cfg.post.y), place(cfg.looks.x, cfg.looks.y)
local RING = cfg.ring and place(cfg.ring.x, cfg.ring.y)
local PAUSE = 4 -- seconds between two lines
local BLOWS = 10 -- then a pupil may rest
local lessons = {} -- by name: { line, at, given, blows, rest }
table.insert(cfg.says, 1, cfg.hello)

local function lesson(p)
	local l = lessons[p.name]
	if not l then
		l = { line = 1, at = -PAUSE, given = false, blows = 0, rest = 0 }
		lessons[p.name] = l
	end
	return l
end
local function pupil(p)
	return p.pupil and not p.ghost and not p.down
end
on("said", function(e)
	if not e.text or not e.by or e.party or not e.by.pupil or distance(e.by) > 6 then
		return
	end
	-- Whoever asks hears it all again.
	local l = lessons[e.by.name]
	local text = string.lower(e.text)
	local asks = string.find(text, "?", 1, true) or string.find(text, string.lower(cfg.name), 1, true)
	if asks and l and l.line > #cfg.says and view.time - l.at > 15 then
		l.line = math.min(2, #cfg.says)
	end
end)

local function spar(p, l)
	if distance(p) >= 1.75 then
		if distance(RING, p) < cfg.radius then
			follow(p, 1.4)
		end
		return
	end
	stop()
	face(p)
	wait(0.6)
	strike(p)
	l.blows += 1
	if l.blows >= BLOWS then
		l.blows, l.rest = 0, view.time + 25
		say("Rest a little, " .. p.name .. ". We go on when you like.")
	end
	wait(1.8)
	let_go()
end

while true do
	if me.ghost then
		wait(2)
	else
		local near = nearest("person", 6, pupil)
		local l = near and lesson(near)
		local fighter = RING and nearest("person", 14, function(p)
			return pupil(p) and distance(RING, p) < cfg.radius and lesson(p).rest < view.time
		end)
		if near and l.line <= #cfg.says then
			stop()
			face(near)
			if view.time - l.at >= PAUSE then
				l.at = view.time
				say(cfg.says[l.line])
				l.line += 1
			end
			wait(0.4)
		elseif near and not l.given then
			l.given = true
			for _, g in cfg.gifts do
				give(near, g.id, g.count, { within = 8 })
			end
		elseif fighter then
			spar(fighter, lesson(fighter))
			wait(0.1)
		elseif distance(POST) > 0.8 then
			go_to(POST, { near = 0.4, within = 10 })
		else
			face(near or LOOKS)
			wait(0.5)
		end
	end
end
