-- An outlaw who holds a fort. The game writes `cfg` above this: posts, looks, hello, ring and
-- radius for the inside of the fort, band and takers by name, and for whoever takes the toll
-- also toll and buy. Whoever pays may pass, whoever stays outside is left alone.
local MIDDLE, INSIDE = place(cfg.ring.x, cfg.ring.y), cfg.radius
local PASS = 1800 -- seconds for which one toll is good
local DEEP = 7 -- metres from the middle where a warning is over
local COIN = cfg.coin
local RAID = cfg.toll == 0 and next(cfg.takers) == nil -- nobody here takes a toll
local paid, met = {}, {}
-- Nobody watches the way during a fight.
function trespasses(p)
	return distance(MIDDLE, p) < INSIDE and not (paid[p.name] and paid[p.name] > view.time)
end

local function against(who, line)
	wanted[who.name] = view.time
	if not foe then
		foe = who.name
		if line then
			say(line)
		end
		tell_party("attack " .. who.name, who)
	end
end
local function struck(by, victim)
	if not by or not victim or by == me or by.down or me.down or me.ghost then
		return
	elseif by.animal then
		if victim == me then
			pest = pest or by
		end
		return
	elseif cfg.band[by.name] or victim ~= me and not cfg.band[victim.name] then
		return
	elseif distance(home, by) > LEASH then
		return
	end
	paid[by.name], wanted[by.name] = nil, view.time
	if victim ~= me then
		against(by)
	elseif not foe then
		against(by, "You will pay for that, " .. by.name .. "!")
	elseif foe ~= by.name and distance(by) < 3 then
		foe = by.name
	end
end
on("hurt", function(e) struck(e.by, me) end)
on("other_hurt", function(e) struck(e.by, e.who) end)

local function amount(list, id)
	local n = 0
	for _, w in list do
		if w.id == id then
			n += w.count
		end
	end
	return n
end
local function price()
	local text = "The road costs " .. cfg.toll .. " coins. I also take "
	for i, w in cfg.buy do
		local many = math.ceil(cfg.toll / w.price) * w.per
		text ..= (if i > 1 then ", " else "") .. many .. " " .. cfg.names[w.id]
	end
	return text .. "."
end
local answered = {}
on("said", function(e)
	if not e.by then
		return
	elseif cfg.band[e.by.name] then
		local word, name = string.match(e.party and e.text or "", "^(%a+) (.+)$")
		if word == "paid" then
			paid[name], wanted[name] = view.time + PASS, nil
		elseif word == "hailed" then
			met[name] = met[name] or {}
			met[name].hailed = met[name].hailed or view.time
		elseif word == "attack" then
			paid[name] = nil
			if e.place and distance(home, e.place) < LEASH then
				wanted[name] = view.time
				if not foe then
					foe, sought = name, e.place
				end
			end
		end
	elseif cfg.toll > 0 and not foe and e.text and not e.party and distance(e.by) < 6 then
		local last = answered[e.by.name]
		if not last or view.time - last > 12 then
			answered[e.by.name] = view.time
			say(if paid[e.by.name] and paid[e.by.name] > view.time then "You have paid. Move along." else price())
		end
	end
end)

-- One change for each revision, as in a shop.
local complained, pending
local function complain(d, why)
	if complained ~= d.name .. why then
		complained = d.name .. why
		say(why)
	end
end
local function deal(t)
	local d, r = t.deal, t.revision
	if not d.active then
		if d.incoming then
			trade(r, "accept")
		end
		return
	elseif not d.mine.revealed then
		trade(r, "reveal")
		return
	elseif d.mine.confirmed then
		return
	end
	local credit, seen = 0, {}
	for _, o in d.theirs.offer do
		if o.id ~= COIN and not seen[o.id] then
			seen[o.id] = true
			for _, w in cfg.buy do
				if w.id == o.id then
					credit += math.floor(amount(d.theirs.offer, o.id) / w.per) * w.price
				end
			end
		end
	end
	local ask = math.max(0, cfg.toll - credit)
	if #d.theirs.wants > 0 then
		complain(d, "You get the road, nothing else.")
	elseif amount(d.mine.wants, COIN) ~= ask then
		trade(r, "request", COIN, ask)
	elseif amount(d.theirs.offer, COIN) >= ask then
		pending = d.name
		trade(r, "confirm")
	else
		complain(d, price())
	end
end
local function settle(t)
	if pending and t and not t.deal then
		if t.note == "Trade completed" then
			paid[pending], wanted[pending] = view.time + PASS, nil
			tell_party("paid " .. pending)
			say(pending .. " has paid. Let them through!")
		end
		pending = nil
	end
end

local function taker_near(p)
	return nearest("person", 40, function(q)
		return cfg.takers[q.name] and distance(q, p) < 5
	end)
end
-- Who comes along without having paid?
local function watch()
	for _, p in all("person", 34, function(p) return not cfg.folk[p.name] end) do
		local m = met[p.name] or {}
		met[p.name] = m
		local inside = distance(MIDDLE, p) < INSIDE
		if paid[p.name] and paid[p.name] > view.time then
			m.since = nil
		elseif not inside then
			m.since = nil
			if RAID and not m.hailed and distance(MIDDLE, p) < INSIDE + 9 then
				m.hailed, m.mine = view.time, true
				tell_party("hailed " .. p.name)
				say(p.name .. "! " .. cfg.hello)
			end
			if cfg.toll > 0 and distance(p) < 14 and (not m.hailed or view.time - m.hailed > 120) then
				m.hailed, m.mine = view.time, true
				say("Halt, " .. p.name .. "! " .. cfg.hello)
			end
		elseif cfg.toll == 0 and taker_near(p) then
			m.since = nil
		else
			if not m.since then
				m.since = view.time
				if cfg.toll > 0 then
					say(p.name .. "! Pay me or turn around!")
				elseif distance(p) < 12 and not m.hailed then
					m.hailed, m.mine = view.time, true
					tell_party("hailed " .. p.name)
					say(if RAID then p.name .. "! " .. cfg.hello else "Hey! Who let you in? Out!")
				end
			end
			local known = cfg.toll > 0 and m.hailed and view.time - m.hailed > 5
			local patience = if known or RAID then 1.5 elseif cfg.toll > 0 then 5 else 7
			-- Whoever was called and still goes on wants to get through for nothing.
			local runs = distance(p.speed, place(0, 0)) > 5.5
			if m.hailed and view.time - m.hailed > 1 and (runs or distance(MIDDLE, p) < DEEP) then
				patience = 0
			end
			if view.time - m.since >= patience then
				-- Only whoever told them says so, or the whole band shouts at once.
				against(p, if m.mine then "You were told, " .. p.name .. "!" else nil)
				return
			end
		end
	end
end

local at, since = 1, 0
local last
while true do
	local t = me.trade
	if me.ghost then
		wait(2)
	elseif foe then
		pending = nil
		fight()
	elseif pest then
		hunt()
	elseif cfg.toll > 0 and t and t.deal then
		stop()
		local who = person(t.deal.name)
		if who and who.seen then
			face(who)
		end
		if t.revision ~= last then
			last = t.revision
			deal(t)
		end
		wait(0.25)
	else
		complained = nil
		settle(t)
		watch()
		if foe then
			continue
		elseif distance(posts[at]) > 1 then
			go_to(posts[at], { near = 0.6, within = 2 })
		else
			if since == 0 then
				since = view.time
			end
			local near = nearest("person", 7, function(p)
				return not cfg.folk[p.name]
			end)
			face(near or LOOKS)
			if #posts > 1 and view.time - since > 20 then
				at, since = at % #posts + 1, 0
			end
			wait(0.4)
		end
	end
end
