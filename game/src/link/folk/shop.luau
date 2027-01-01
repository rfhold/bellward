-- A shop. The game writes `cfg` and lesson.luau above this: name, post, looks, hello, sell, buy, names, coin.
local POST, LOOKS = place(cfg.post.x, cfg.post.y), place(cfg.looks.x, cfg.looks.y)
local TRIP = 240 -- seconds between two walks to the chest
local COIN = cfg.coin
local SHUT = -2 -- reputation at which an honest shop turns people away
local greeted, answered = {}, {}
local trip = 20

local function refused(who)
	if cfg.school then
		-- A lesson, not a business.
		return who and not open(who, "trade")
	end
	return not cfg.open and who and (who.reputation or 0) <= SHUT
end
local turned = {}
local function refuse(who)
	local last = turned[who.name]
	if not last or view.time - last > 60 then
		turned[who.name] = view.time
		if cfg.school then
			say("One trade is all I teach, " .. who.name .. ".")
			return
		end
		say("Not with that red mark on you, " .. who.name .. ". Only smugglers trade with killers.")
	end
end

local function sheet(list)
	local words = {}
	for _, w in list do
		local many = if w.per > 1 then w.per .. " " else ""
		table.insert(words, many .. cfg.names[w.id] .. " " .. w.price)
	end
	return words
end
-- One text holds 200 letters, so a long list says how it ends.
local function told(start, list)
	local text = start
	for i, word in sheet(list) do
		local more = (if i > 1 then ", " else "") .. word
		if #text + #more > 185 then
			return text .. " and more."
		end
		text ..= more
	end
	return text .. "."
end
local function row(list, id)
	for _, w in list do
		if w.id == id then
			return w
		end
	end
	return nil
end
local function amount(list, id)
	local n = 0
	for _, w in list do
		if w.id == id then
			n += w.count
		end
	end
	return n
end

on("said", function(e)
	if not e.text or not e.by or e.party or distance(e.by) > 6 then
		return
	end
	local text = string.lower(e.text)
	local mine = string.find(text, string.lower(cfg.name), 1, true)
	local asks = false
	for _, word in { "sell", "buy", "price", "cost", "trade", "shop", "wares", "goods", "coin" } do
		asks = asks or string.find(text, word, 1, true) ~= nil
	end
	if not (mine or asks and distance(e.by) < 4) then
		return
	end
	local last = answered[e.by.name]
	if last and view.time - last < 12 then
		return
	end
	answered[e.by.name] = view.time
	if refused(e.by) then
		refuse(e.by)
		return
	end
	if string.find(text, "sell", 1, true) and string.find(text, " i ", 1, true) then
		say(told("I take, in coins: ", cfg.buy))
	else
		say(told("In coins: ", cfg.sell))
		wait(1.5)
		say("Invite me to trade and ask for what you want. I also take goods.")
	end
end)
on("hurt", function(e)
	if e.by and e.by ~= me then
		call_out("help")
		say("Guards!")
		flee(e.by)
		wait(4)
		stop()
	end
end)

-- What is owed for what they ask and give, or nil and the reason.
local function reckon(d)
	local due, gives = 0, {}
	for _, w in d.theirs.wants do
		if w.id ~= COIN then
			local r = row(cfg.sell, w.id)
			if not r then
				return nil, "I do not sell " .. (cfg.names[w.id] or "that") .. "."
			elseif amount(me.trade.pack, w.id) < w.count then
				return nil, "I have only " .. amount(me.trade.pack, w.id) .. " " .. cfg.names[w.id] .. "."
			end
			if cfg.school and w.count > 1 then
				return nil, "One for each pupil."
			end
			due += math.ceil(w.count / r.per) * r.price
			gives[w.id] = w.count
		end
	end
	local credit = 0
	local seen = {}
	for _, o in d.theirs.offer do
		if o.id ~= COIN and not seen[o.id] then
			seen[o.id] = true
			local r = row(cfg.buy, o.id)
			if not r then
				return nil, "I have no use for " .. (cfg.names[o.id] or "that") .. "."
			end
			credit += math.floor(amount(d.theirs.offer, o.id) / r.per) * r.price
		end
	end
	return { due = due, credit = credit, paid = amount(d.theirs.offer, COIN), gives = gives }
end
-- The next single step of a deal. One change for each revision, or two people talk past each other.
local complained
local function complain(d, why)
	if complained ~= d.name .. why then
		complained = d.name .. why
		say(why)
	end
end
local function deal(t)
	local d, r = t.deal, t.revision
	local who = person(d.name)
	if refused(who) then
		refuse(who)
		trade(r, "cancel")
		return
	end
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
	local bill, why = reckon(d)
	if not bill then
		complain(d, why)
		return
	end
	local owe = bill.due - bill.credit
	local due = math.max(0, bill.paid - owe)
	local back = math.min(due, amount(t.pack, COIN))
	if back < due and (#d.theirs.wants > 0 or back == 0) then
		-- They decide: nothing changes hands before they confirm as well.
		complain(d, "I am " .. due - back .. " short of coin. Ask for goods worth that, or let it go.")
	end
	local gives = table.clone(bill.gives)
	if back > 0 then
		gives[COIN] = back
	end
	for _, stack in t.pack do
		local want = math.min(gives[stack.id] or 0, stack.count)
		gives[stack.id] = (gives[stack.id] or 0) - want
		local now = 0
		for _, o in d.mine.offer do
			if o.slot == stack.slot then
				now = o.count
			end
		end
		if now ~= want then
			trade(r, "offer", stack.slot, want)
			return
		end
	end
	local ask = math.max(0, owe)
	if amount(d.mine.wants, COIN) ~= ask then
		trade(r, "request", COIN, ask)
		return
	end
	-- They may want more coins than their goods are worth.
	if amount(d.theirs.wants, COIN) > back then
		complain(d, "That is worth " .. math.max(0, -owe) .. " coins to me.")
		return
	end
	if bill.paid >= owe and #d.mine.offer > 0 and #d.theirs.offer > 0 then
		trade(r, "confirm")
	elseif #d.theirs.offer > 0 and #d.mine.offer == 0 then
		complain(d, "That is not worth a coin yet. Add some, or ask for something.")
	end
end

-- One thing to fetch or to put away at the chest.
local function errand(t)
	for _, stack in t.chest do
		local r = row(cfg.sell, stack.id)
		if r and #t.pack < 24 and amount(t.pack, stack.id) < r.stock then
			return "withdraw", stack.slot, math.min(stack.count, r.stock)
		end
	end
	if #t.pack > 20 and #t.chest < 27 then
		for _, stack in t.pack do
			if row(cfg.buy, stack.id) and not row(cfg.sell, stack.id) then
				return "deposit", stack.slot, stack.count
			end
		end
	end
	return nil
end
local function restock()
	local c = me.trade.nearest_chest
	if not c or not go_to(place(c.x, c.y), { near = 1.9, within = 60 }) then
		return
	end
	for _ = 1, 40 do
		local t = me.trade
		local what, slot, count = errand(t)
		if not what or t.deal or not t.at_chest then
			break
		end
		trade(t.revision, what, slot, count)
		wait(0.3)
	end
end

local seen
while true do
	local t = me.trade
	if me.ghost or not t then
		wait(2)
	elseif t.deal then
		stop()
		local who = person(t.deal.name)
		if who and who.seen then
			face(who)
		end
		if t.revision ~= seen then
			seen = t.revision
			deal(t)
		end
		wait(0.25)
	else
		complained = nil
		local near = nearest("person", 5, function(p)
			return not cfg.folk[p.name] and not p.ghost
		end)
		if distance(POST) > 0.8 then
			go_to(POST, { near = 0.4, within = 40 })
		elseif near and cfg.school then
			face(near)
			teach(5)
		elseif near then
			face(near)
			local seen = greeted[near.name]
			if refused(near) then
				refuse(near)
			elseif not seen or view.time - seen > 1800 then
				greeted[near.name] = view.time
				say(cfg.hello)
			end
		else
			face(LOOKS)
			if view.time > trip then
				trip = view.time + TRIP
				if errand(t) then
					restock()
				end
			end
		end
		wait(0.5)
	end
end
