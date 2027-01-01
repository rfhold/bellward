-- How guards and outlaws fight. It stands above the script of each, below `cfg`.
local LEASH = 32 -- metres from home it goes after somebody
local LOOKS = place(cfg.looks.x, cfg.looks.y)
local posts = {}
for _, p in cfg.posts do
	table.insert(posts, place(p.x, p.y))
end
local home = posts[1]
local blows = {} -- by attacker: { on = victim, first, last, warned }
local hits = {} -- by attacker and victim: when the last one was
local FORGET = 20 -- seconds after which a blow no longer counts
local foe -- the name of whom I fight
local pest -- an animal that bit me
local sought -- where the others saw the foe, before I see it myself
-- Whom else I have a reason to fight, by name, and since when. Only bystanders are spared, or two
-- enemies side by side would cover each other for ever.
local wanted = {}
local trespasses -- (who): reason enough by the script below
on("died", function() foe, pest, wanted = nil, nil, {} end)
local function enemy(p)
	if p.name == foe then
		return true
	elseif cfg.folk[p.name] then
		return false
	end
	local since = wanted[p.name]
	return since ~= nil and view.time - since < FORGET or trespasses ~= nil and trespasses(p)
end
-- Whoever has fallen or is far away is none any more. Outlaws remember the others as long as they see them.
local function forget()
	for _, p in view.others do
		if wanted[p.name] then
			if p.down or p.ghost or distance(home, p) > LEASH then
				wanted[p.name] = nil
			elseif cfg.band then
				wanted[p.name] = view.time
			end
		end
	end
end

-- A sword sweeps through all in front of it. Would a blow from here at the foe meet a bystander?
-- It reaches 1.9 m and 75 degrees to each side; both are wider here, for people move
-- while the blade is on its way.
local REACH, ARC = 2.4, 0
local function spares(from, who)
	local fx, fy = who.at.x - from.x, who.at.y - from.y
	local far = math.sqrt(fx * fx + fy * fy)
	for _, p in view.others do
		if not p.down and not p.ghost and not enemy(p) then
			local x, y = p.at.x - from.x, p.at.y - from.y
			local d = math.sqrt(x * x + y * y)
			if d < REACH and (d < 0.3 or far < 0.1 or (x * fx + y * fy) / (d * far) > ARC) then
				return false
			end
		end
	end
	return true
end
-- The nearest place around the foe from where no bystander is hit.
local function side(who)
	local best, least = nil, math.huge
	for i = 0, 11 do
		local turn = i * math.pi / 6
		local p = place(who.at.x + math.cos(turn) * 1.55, who.at.y + math.sin(turn) * 1.55)
		if distance(p) < least and spares(p, who) then
			best, least = p, distance(p)
		end
	end
	return best
end
-- Only the nearest two strike. With more around the foe each has a friend in its sweep, and
-- then nobody would ever strike.
local ROOM, BACK = 2, 3.8
local function crowded(who)
	local mine, nearer = distance(who), 0
	for _, p in view.others do
		if not p.down and not p.ghost and not enemy(p) then
			local d = distance(who, p)
			if d < BACK and (d < mine or d == mine and p.name < me.name) then
				nearer += 1
			end
		end
	end
	return nearer >= ROOM
end
-- An arrow stops in the first body on its way.
local function clear(who)
	local fx, fy = who.at.x - me.at.x, who.at.y - me.at.y
	local far = math.sqrt(fx * fx + fy * fy)
	for _, p in view.others do
		if not p.down and not p.ghost and not enemy(p) then
			local x, y = p.at.x - me.at.x, p.at.y - me.at.y
			local along = (x * fx + y * fy) / far
			if along > 0 and along < far and math.abs(x * fy - y * fx) / far < 1.2 then
				return false
			end
		end
	end
	return true
end
local function shoot(who)
	if distance(who) > 14 then
		follow(who, 11, { run = true })
	elseif distance(who) < 5 and me.stamina > 30 then
		keep_distance(who, 8, { run = true })
		wait(0.5)
	elseif clear(who) then
		stop()
		strike(who)
	else
		circle(who, 9)
		wait(0.3)
	end
end
-- Where they are after so many seconds, if they go on like this.
local function ahead(who, seconds)
	return place(who.at.x + who.speed.x * seconds, who.at.y + who.speed.y * seconds)
end
local function over()
	foe = nil
	let_go()
	stop()
	face()
end
local function fight()
	local lost = view.time
	while foe do
		forget()
		local who = person(foe)
		if me.ghost then
			return over()
		end
		if who and who.seen then
			lost = view.time
		end
		if sought and not (who and who.seen) and distance(home) < LEASH then
			-- In short steps, for the foe may come my way.
			if go_to(sought, { near = 2, run = true, within = 0.3 }) or view.time - lost > 5 then
				sought = nil
				lost = view.time
			end
			continue
		end
		sought = nil
		if not who or who.down or who.ghost or view.time - lost > 6 or distance(home) > LEASH then
			blows[foe], hits[foe], wanted[foe] = nil, nil, nil
			return over()
		end
		if not who.seen then
			go_to(who.at, { near = 1, run = true, within = 1 })
		elseif not cfg.bow and distance(who) < BACK + 0.5 and crowded(who) then
			if distance(who) < BACK - 0.3 then
				keep_distance(who, BACK)
			else
				stop()
				face(who)
			end
			wait(0.2)
		elseif not cfg.bow and distance(who) < 3 and not spares(me.at, who) then
			local p = side(who)
			if p then
				go_to(p, { near = 0.2, run = true, within = 0.5 })
			end
		else
			if cfg.bow and distance(who) > 2.5 then
				shoot(who)
			elseif distance(who) < 1.75 or distance(ahead(who, 0.25)) < 1.5 then
				-- Whoever walks on into the blow hits those behind.
				stop()
				strike(who)
			elseif danger(0.4) and distance(who) > 3 then
				block(who)
				wait(0.3)
				let_go()
			elseif distance(who) > 3 and distance(who.speed, place(0, 0)) > 5 then
				-- Nobody catches a runner from behind.
				go_to(ahead(who, math.min(1, distance(who) / 12)), { near = 0.3, run = true, within = 0.2 })
			else
				follow(who, 1.4, { run = true })
			end
		end
		wait(0.1)
	end
end
-- It bit first. Nobody runs far after an animal.
local function hunt()
	local since = view.time
	while pest and not foe and pest.seen and not pest.down and view.time - since < 20 and distance(home) < 16 do
		local far = distance(pest)
		if far < 1.75 or cfg.bow and far < 12 then
			stop()
			strike(pest)
		elseif far < 9 then
			follow(pest, 1.4, { run = true })
		else
			break
		end
		wait(0.1)
	end
	pest = nil
	let_go()
	stop()
	face()
end

