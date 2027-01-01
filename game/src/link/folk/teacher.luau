-- A teacher on the island in the sky. The game writes `cfg` and lesson.luau above this: name, post,
-- looks, posts, hello, lessons, folk, and ring with radius for whoever spars.
local POST, LOOKS = place(cfg.post.x, cfg.post.y), place(cfg.looks.x, cfg.looks.y)
local RING = cfg.ring and place(cfg.ring.x, cfg.ring.y)
local FAR = 7 -- metres at which a pupil is spoken to
local shown = {} -- by step: when it was last shown
local struck = {} -- by pupil: when the last blow came

-- Each thing is shown once to whoever comes, not to everybody again.
local function show(step)
	if shown[step] and view.time - shown[step] < 40 then
		return
	end
	shown[step] = view.time
	wait(1)
	if step == "cook" then
		make("Bread", 1)
	elseif step == "craft" then
		make("Hemp rope", 1)
	elseif step == "cast" then
		local bowl = place(cfg.posts[2].x, cfg.posts[2].y)
		face(bowl)
		wait(0.4)
		cast("bolt", bowl)
		wait(0.6)
		let_go()
	end
end
-- Whoever has waited longest for a blow, and still needs one.
local function fighter()
	local best
	for _, p in view.others do
		if pupil(p) and distance(RING, p) < cfg.radius and (open(p, "block") or open(p, "roll")) then
			if not best or (struck[p.name] or 0) < (struck[best.name] or 0) then
				best = p
			end
		end
	end
	return best
end
local function spar(p)
	if distance(p) >= 1.75 then
		follow(p, 1.4)
		return
	end
	stop()
	face(p)
	wait(0.7)
	strike(p)
	struck[p.name] = view.time
	wait(1.8)
	let_go()
end

while true do
	if me.ghost then
		wait(2)
	else
		local step = teach(FAR)
		if step then
			show(step)
		end
		local foe = RING and fighter()
		if foe then
			spar(foe)
			wait(0.1)
		elseif distance(POST) > 0.8 then
			go_to(POST, { near = 0.4, within = 10 })
		else
			face(nearest("person", FAR, pupil) or LOOKS)
			wait(0.3)
		end
	end
end
