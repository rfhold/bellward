-- The verbs and senses of Bellward for scripts. This file and guide/ are all that names the game.
-- `look` takes a view in the shape of game/src/bots/view.rs, `out` gives a Change of orders.rs.
local kit = ...
local api, fail, near, kind = kit.api, kit.fail, kit.near, kit.kind
local huge = math.huge
local GHOST = "you are a ghost"

-- What the game knows -----------------------------------------------------
-- Element, reach in metres, whether it needs a page, whether it goes all around me.
local function spell(element, reach, page, round)
	return { element = element, reach = reach, page = page or false, round = round or false }
end
local SPELLS = {
	beam = spell("arcane", 12), orb = spell("arcane", 30), nova = spell("arcane", 4.25, false, true),
	fire = spell("fire", 8.85), bolt = spell("fire", 30), inferno = spell("fire", 12, true),
	breath = spell("fire", 8.85, true),
	ice = spell("ice", 8.85), frost = spell("ice", 4.25, false, true), lance = spell("ice", 12, true),
	heal = spell("life", 12), mend = spell("life", 4.1), revive = spell("life", 4.1, true),
	push = spell("wind", 8.85), gust = spell("wind", 4.25, false, true), vortex = spell("wind", 8, true),
	guard = spell("ward", 0), wall = spell("ward", 6), dome = spell("ward", 0, true, true),
	chain = spell("storm", 12), burst = spell("storm", 4.1, false, true), strike = spell("storm", 10, true),
}
local ELEMENTS = { arcane = true, fire = true, ice = true, life = true, storm = true, ward = true, wind = true }
local TOOLS = { axe = true, pickaxe = true, sickle = true, hammer = true, knife = true, needle = true, chisel = true }
for _, name in
	{ "hurt", "healed", "other_hurt", "other_down", "cast_at_me", "out_of_runes",
		"stamina_empty", "broken", "done", "refused", "said", "invited", "died", "risen", "level", "found",
		"dropped", "made", "lost", "new_circle", "teleport_broke", "teleported",
		"lesson", "rang", "duel" }
do
	kit.events[name] = true
end

-- Words of older scripts. Their authors have only these lines to go by.
local ONLY_FRIENDS = " tells of everybody in sight. Ask `e.who.friend` or `e.who.party` if you mean only them."
kit.gone_events.ally_hurt = "`ally_hurt` is now `other_hurt`, which" .. ONLY_FRIENDS
kit.gone_events.ally_down = "`ally_down` is now `other_down`, which" .. ONLY_FRIENDS
kit.gone_events.foe_down =
	"`foe_down` is now `other_down`, which tells of everybody in sight. Nobody is marked as a foe any more. Compare `e.who.name` with the names your script fights."
local CHOOSE = "`nearest(\"person\", 20, function(p) return state.fight[p.name] end)`"
kit.gone.oppose =
	"`oppose` is gone: nobody is marked as a foe any more, your script alone decides whom it fights. Keep names in `state` and look for them: "
	.. CHOOSE .. "."
kit.gone.forget = "`forget` is gone. `unfriend(who)` takes back `befriend(who)`. Foes are not marked any more."
local GONE_KINDS = {
	foe = "Nobody is marked as a foe any more, your script alone decides whom it fights. Look for them with a function: "
		.. CHOOSE .. ". In a practice fight `sparring()` is your opponent.",
	ally = "`\"ally\"` is gone. Use `\"friend\"` for those you befriended or `\"party\"` for those in your party.",
	stranger = "`\"stranger\"` is gone. Use `\"person\"`, or a function: `nearest(\"person\", 20, function(p) return not p.friend end)`.",
}
local GONE_FIELDS = {
	kind = "`kind` is gone: nobody is marked as ally, foe or stranger any more. A person has `friend` and `party`, true or false, and your script alone decides whom it harms or helps.",
	team = "`team` is gone. A person has `party`, true if it is in yours, and `view.party` has the names.",
}

-- Senses ------------------------------------------------------------------
local DATA = {} -- a key no script has
local me, view, seen_now = {}, nil, {}
local people, change, slots = {}, {}, {}
-- Whoever had to make room for others, for as long as the script holds them.
local parted = setmetatable({}, { __mode = "v" })
-- Names, as the game keeps them and with what this script has just changed.
local friends, party, invited = {}, {}, {}

-- Places can be added, taken from each other and multiplied by a number.
local POINT = {}
local function point(x, y)
	return setmetatable({ x = x, y = y }, POINT)
end
local function both(a, b)
	local fine = type(a) == "table" and type(b) == "table"
	-- Raw, because reading `x` of a person is an error of its own.
	if not (fine and rawget(a, "x") and rawget(a, "y") and rawget(b, "x") and rawget(b, "y")) then
		fail("Only places with x and y can be added or taken from each other. Use `who.at`, not `who`.")
	end
end
POINT.__metatable = "place"
function POINT.__add(a, b)
	both(a, b)
	return point(a.x + b.x, a.y + b.y)
end
function POINT.__sub(a, b)
	both(a, b)
	return point(a.x - b.x, a.y - b.y)
end
function POINT.__mul(a, b)
	if type(a) == "number" then
		a, b = b, a
	end
	if type(b) ~= "number" then
		fail("A place can only be multiplied by a number.")
	end
	return point(a.x * b, a.y * b)
end
function POINT.__unm(a)
	return point(-a.x, -a.y)
end
local function short(p)
	return "(" .. kit.show(p.x, 1) .. ", " .. kit.show(p.y, 1) .. ")"
end
kit.named.place = short

local PLACES = { at = true, speed = true, facing = true, body = true }
local function has(list)
	local set = {}
	for _, name in list do
		set[name] = true
	end
	return set
end
local BODY = has({ "id", "life", "name", "animal", "at", "speed", "facing", "health", "down", "doing", "weapons",
	"rolling", "chilled", "frozen", "seen", "friend", "party", "ghost", "height", "teleporting", "pupil" })
local MINE = has({ "id", "name", "at", "speed", "facing", "health", "stamina", "enduring", "poisoned", "runes", "pages",
	"doing", "weapons", "pack", "can_roll", "own_rest", "broken", "rolling", "wet", "helpless",
	"ghost", "body", "seen", "down", "height", "most_health", "costs", "most_runes", "skills",
	"belt", "working", "meal", "fortified", "making", "worn", "counts", "tools", "party", "friends", "friend", "animal",
	"talking", "teleporting", "circles", "indoors", "saddle", "rope", "wasteland", "stakes", "trade", "voice",
	"to_learn" })
-- Whoever hurts me may be an animal, so it has the fields of a person too. They are empty.
local ANIMAL = table.clone(BODY)
ANIMAL.kind, ANIMAL.distance = true, true
ANIMAL.move, ANIMAL.progress = true, true
ANIMAL.mount, ANIMAL.wary = true, true
local VIEW = has({ "time", "lag", "me", "others", "animals", "spells", "wards", "items", "marks", "solids", "spots",
	"shoals", "stations", "friends", "party", "invited_by", "invited", "duel" })

local function unknown(what, key, fields)
	if GONE_FIELDS[key] then
		fail(GONE_FIELDS[key])
	end
	fail("`" .. tostring(key) .. "` is not a field of " .. what .. "." .. near(key, kit.names(fields)))
end
local function field(what, fields, get)
	return {
		__index = function(self, key)
			local data = rawget(self, DATA)
			local value = data[key]
			if value == nil then
				value = get(self, key, data)
				if value == nil and not fields[key] then
					unknown(what, key, fields)
				end
			elseif PLACES[key] and not getmetatable(value) then
				setmetatable(value, POINT)
			end
			return value
		end,
		__newindex = function()
			fail("What the senses show cannot be changed. Keep your own values in `state` or in your own tables.")
		end,
		__iter = function(self)
			local all = {}
			for key in fields do
				all[key] = self[key]
			end
			return next, all
		end,
	}
end
local body_meta = field("a person", BODY, function(self, key, data)
	if key == "seen" then
		-- The number may belong to somebody else by now.
		return seen_now[data.id] == true and rawequal(people[data.id], self)
	elseif key == "friend" then
		return friends[data.name] == true
	elseif key == "party" then
		return party[data.name] == true
	elseif key == "animal" then
		return false
	end
	return nil
end)
body_meta.__metatable = "person"
body_meta.__unkept = "is a person and cannot be kept. Keep its `name` and use `person(name)`."
kit.named.person = function(p)
	local data = p[DATA]
	local name = data.name
	if name == nil or name == "" then
		name = tostring(data.id)
	end
	return name .. (data.at and " at " .. short(data.at) or "")
end
local animal_meta = field("an animal", ANIMAL, function(_, key, data)
	if key == "seen" then
		return seen_now[data.id] == true
	elseif key == "animal" then
		return true
	elseif key == "friend" or key == "party" then
		return false
	elseif key == "name" then
		return ""
	end
	return nil
end)
animal_meta.__metatable = "animal"
animal_meta.__unkept = "is an animal and cannot be kept. Keep single values of it."
kit.named.animal = function(p)
	local data = p[DATA]
	return data.kind .. (data.at and " at " .. short(data.at) or "")
end
local function is_animal(thing)
	return getmetatable(thing) == "animal"
end
local RUNES = { __metatable = "runes" }
function RUNES.__index(t, key)
	if key == "arcana" then
		return rawget(t, "arcane")
	end
	return unknown("me.runes", key, ELEMENTS)
end
local SKILLS = { __metatable = "skills" }
function SKILLS.__index(t, key)
	return unknown("me.skills", key, t)
end
local BELT = { __metatable = "belt" }
function BELT.__index(_, key)
	return if TOOLS[key] then nil else unknown("me.belt", key, TOOLS)
end
local mine_meta = field("me", MINE, function(_, key, data)
	if key == "seen" then
		return true
	elseif key == "down" then
		return data.health <= 0
	elseif key == "party" or key == "friends" then
		return table.clone(view and view[key] or {})
	elseif key == "friend" then
		-- `by` and `who` of an event can be me. Whoever leaves out friends and party means me too.
		return true
	elseif key == "animal" then
		return false
	end
	return nil
end)
mine_meta.__metatable = "me"
mine_meta.__unkept = "is `me` and cannot be kept. Keep single values of it."
kit.named.me = function()
	return "me at " .. short(me[DATA].at)
end
me[DATA] = {}
setmetatable(me, mine_meta)
api.me = me

local function body(id, meta)
	if id == nil then
		return nil
	elseif id == me[DATA].id then
		return me
	end
	local p = people[id]
	if not p then
		p = parted[id] or setmetatable({ [DATA] = { id = id, last = kit.now } }, meta or body_meta)
		people[id], parted[id] = p, nil
	end
	return p
end
local OWNED = {
	__metatable = "owned",
	__index = function(_, key)
		if GONE_FIELDS[key] then
			fail(GONE_FIELDS[key] .. " Here ask the `owner`.")
		end
		return nil
	end,
}
-- Lists are made when a script first asks for them.
local function owned(list)
	for _, v in list do
		v.owner = body(v.owner)
		setmetatable(v, OWNED)
	end
	return list
end
local function placed(list)
	for _, v in list do
		setmetatable(v.at, POINT)
		for key in PLACES do
			if v[key] and not getmetatable(v[key]) then
				setmetatable(v[key], POINT)
			end
		end
	end
	return list
end
local view_meta = field("view", VIEW, function(self, key)
	local raw, made = view, nil
	if key == "me" then
		return me
	elseif key == "others" or key == "animals" then
		made = {}
		for _, p in raw[key] or {} do
			made[#made + 1] = people[p.id]
		end
	elseif key == "spells" or key == "wards" then
		made = owned(placed(raw[key] or {}))
	elseif key == "items" or key == "marks" or key == "solids" or key == "spots"
		or key == "stations" or key == "shoals" then
		made = placed(raw[key] or {})
	elseif key == "duel" then
		-- Most of the time there is none, and an empty one would look like one.
		if not raw.duel then
			return nil
		end
		made = table.clone(raw.duel)
	elseif VIEW[key] then
		made = table.clone(raw[key] or {})
	else
		return nil
	end
	self[DATA][key] = made
	return made
end)
view_meta.__metatable = "view"
view_meta.__unkept = "is the view and cannot be kept."
kit.named.view = function()
	return "view"
end
local sight = setmetatable({ [DATA] = {} }, view_meta)
api.view = sight

local function mark(value, most)
	if type(value) ~= "number" or value ~= value or value == huge or value == -huge then
		return false
	end
	return math.abs(value) <= (most or 1e6)
end
-- The place of a thing: a person, an item, a spell or a place itself. Nil if it has none.
local function where(thing, verb)
	if thing == nil then
		return nil
	end
	if type(thing) == "table" then
		if rawget(thing, DATA) then
			return thing.at
		end
		local at = thing.at or thing
		if type(at) == "table" and at.x ~= nil and at.y ~= nil then
			if not (mark(at.x) and mark(at.y)) then
				fail(verb .. " got a place whose x or y is not a usable number.")
			end
			return at
		end
	end
	return fail(verb .. " needs a person or a place such as `{ x = 1, y = 2 }`, got " .. kit.show(thing, 1) .. ".")
end
function api.place(x, y)
	if not (mark(x) and mark(y)) then
		fail("place needs two numbers, got " .. kind(x) .. " and " .. kind(y) .. ".")
	end
	return point(x, y)
end
local function apart(a, b)
	return math.sqrt((a.x - b.x) ^ 2 + (a.y - b.y) ^ 2)
end
function api.distance(a, b)
	a, b = where(a, "distance"), where(if b == nil then me else b, "distance")
	return a and b and apart(a, b) or huge
end
local function toward(a, b)
	local d = apart(a, b)
	if d < 0.001 then
		return point(me.facing.x, me.facing.y)
	end
	return point((b.x - a.x) / d, (b.y - a.y) / d)
end
function api.direction(a, b)
	a, b = where(a, "direction"), where(b, "direction")
	if a and b then
		return toward(a, b)
	end
	return nil
end
function api.person(id)
	if type(id) == "string" then
		if id == me.name then
			return me
		end
		local found = nil
		for _, p in people do
			local data = p[DATA]
			-- Whoever comes back has another number: the one seen last.
			if data.name == id and (not found or data.last > found[DATA].last) then
				found = p
			end
		end
		return found
	elseif type(id) ~= "number" then
		fail("person needs a name or an id, got " .. kind(id) .. ".")
	end
	local p = if id == me.id then me else people[id]
	return if is_animal(p) then nil else p
end

local function up(p)
	return not p.down and not p.ghost
end
local KINDS = {
	person = up,
	friend = function(p)
		return p.friend and up(p)
	end,
	party = function(p)
		return p.party and up(p)
	end,
	-- Whoever can be revived.
	fallen = function(p)
		return p.ghost == "bound" or p.down and not p.ghost
	end,
}
local THINGS = { animal = "animals", item = "items", solid = "solids", spell = "spells", ward = "wards",
	spot = "spots", shoal = "shoals", station = "stations" }
local function every_one(name, within, pick, verb)
	if type(within) ~= "number" then
		fail("The second value of " .. verb .. " is a distance in metres, got " .. kind(within) .. ".")
	elseif pick ~= nil and type(pick) ~= "function" then
		fail("The third value of " .. verb .. " is a function that says yes or no to each, got " .. kind(pick) .. ".")
	end
	local found = {}
	if KINDS[name] then
		for _, p in sight.others do
			if KINDS[name](p) then
				found[#found + 1] = p
			end
		end
	elseif THINGS[name] then
		for _, v in sight[THINGS[name]] do
			if not (name == "spell" and v.owner == me or name == "animal" and v.down) then
				found[#found + 1] = v
			end
		end
	else
		local all = kit.names(KINDS)
		for key in THINGS do
			all[#all + 1] = key
		end
		table.sort(all)
		fail(
			GONE_KINDS[name] or verb .. " does not know `" .. kit.show(name) .. "`." .. near(name, all) .. " It knows: "
				.. table.concat(all, ", ")
		)
	end
	local chosen = {}
	for _, v in found do
		if apart(v.at, me.at) <= within and (not pick or pick(v)) then
			chosen[#chosen + 1] = v
		end
	end
	return chosen
end
function api.nearest(name, within, pick)
	local best, least = nil, huge
	for _, v in every_one(name, within or huge, pick, "nearest") do
		local d = apart(v.at, me.at)
		if d < least then
			best, least = v, d
		end
	end
	return best
end
function api.all(name, within, pick)
	local found, far, order = every_one(name, within or huge, pick, "all"), {}, {}
	for i, v in found do
		far[v], order[v] = apart(v.at, me.at), i
	end
	table.sort(found, function(a, b)
		if far[a] ~= far[b] then
			return far[a] < far[b]
		end
		return order[a] < order[b]
	end)
	return found
end
function api.danger(within)
	local best, least = nil, within or 1
	for _, v in sight.spells do
		if v.owner ~= me and v.meets and v.meets <= least then
			best, least = v, v.meets
		end
	end
	return best
end
-- Who practises against me, as far as I see them. Nil in the world.
function api.sparring()
	local id = view and view.sparring
	return if id and seen_now[id] then body(id) else nil
end

-- Verbs -------------------------------------------------------------------
-- Three parts of the body work on their own: hands, walk and legs (roll, dash, pick up).
-- Each has one job. A new job for a part ends the old one.
local ORDER = { "hands", "walk", "legs" }
local finished = {}
kit.events.outcome = true
local function finish(job, status, reason)
	local r = job.result
	r.status, r.reason, r.ended = status, reason, kit.now
	r.ok = status == "completed"
	job.done = true
	table.freeze(r)
	if #finished < 16 then
		finished[#finished + 1] = { kind = "outcome", result = r }
	end
end
local function clear(part)
	local old = slots[part]
	if old and not old.done then
		if old.result then
			finish(old, "cancelled", "interrupted")
		else
			old.done, old.ok, old.why = true, false, "interrupted"
		end
	end
	slots[part] = nil
end
local function once(what)
	change.once = change.once or {}
	if #change.once < 5 then
		table.insert(change.once, what)
	end
end
-- `check` returns nil while the job goes on, then whether it worked and why not.
local function work(part, limit, check, quit)
	clear(part)
	local job = { began = kit.now, limit = limit, check = check, quit = quit, done = false }
	slots[part] = job
	repeat
		kit.pause()
	until job.done
	if job.ok then
		return true
	end
	return false, job.why
end
-- Even what fails at once lets time pass, so a loop of verbs never hangs.
local function no(why)
	kit.pause()
	return false, why
end
-- For what the hands do beside a walk: no part of the body is taken for it. Nil if nothing came of it.
local function soon(check)
	local first, began = kit.now, kit.now
	repeat
		kit.pause()
		local ok, why = check()
		if ok ~= nil then
			return ok, why
		elseif me.ghost then
			return false, GHOST
		end
		-- It has to wait for its turn.
		if me.rolling or me.helpless or slots.legs and not slots.legs.done then
			began = kit.now
		end
	until kit.now - began > 0.6 or kit.now - first > 3
	return nil
end

local function options(verb, given, known)
	if given == nil then
		return {}
	end
	if type(given) ~= "table" or rawget(given, DATA) then
		fail("The last value of " .. verb .. " is a table of options, got " .. kit.show(given, 1) .. ".")
	end
	local all = kit.names(known)
	for key, value in given do
		if known[key] == nil then
			fail(
				verb .. " has no option `" .. kit.show(key) .. "`." .. near(key, all) .. " It knows: "
					.. table.concat(all, ", ")
			)
		end
		if type(value) ~= known[key] or known[key] == "number" and not mark(value) then
			fail("The option `" .. key .. "` of " .. verb .. " needs a " .. known[key] .. ", got " .. kit.show(value, 1) .. ".")
		end
	end
	return given
end
local function metres(value, verb, default)
	if value == nil and default then
		return default
	end
	if not mark(value) or value < 0 then
		fail(verb .. " needs a distance in metres, got " .. kit.show(value, 1) .. ".")
	end
	return value
end
local function someone(who, verb)
	if who == nil then
		return nil
	end
	if type(who) ~= "table" or not rawget(who, DATA) or who == me then
		fail(verb .. " needs another person, such as `nearest(\"person\")`, got " .. kit.show(who, 1) .. ".")
	end
	-- Not whoever has the number of one who left.
	return if rawequal(people[who.id], who) then who else nil
end
local function copy(p)
	return { x = p.x, y = p.y }
end
local BUTTONS = has({ "left", "right", "space", "1", "2", "3" })
function api.press(key, thing)
	if not BUTTONS[key] then
		fail('press needs "left", "right", "space", "1", "2" or "3".')
	end
	if not me.animal then
		return false, "not an animal"
	end
	local at = if thing == nil then me.at + me.facing else where(thing, "press")
	if not at then
		return false, "no target"
	end
	change.raw = { press = key, aim = copy(at) }
	return true
end
local function target(thing, verb)
	local id = if thing ~= me and type(thing) == "table" and rawget(thing, DATA) then thing.id else nil
	if id and rawequal(people[id], thing) then
		return { who = id }
	end
	return { place = copy(where(thing, verb)) }
end

-- Walking that lasts.
local function around(verb, who, near_by, far, turn, run)
	if not someone(who, verb) then
		return false, "no target"
	end
	clear("walk")
	change.walk = { around = { who = who.id, near = near_by, far = far, turn = turn } }
	change.run = run or false
	return true
end
local RUN = { run = "boolean" }
function api.keep_distance(who, far, given)
	far = metres(far, "keep_distance")
	local o = options("keep_distance", given, RUN)
	return around("keep_distance", who, math.max(far - 0.7, 0), far + 0.7, 0, o.run)
end
function api.circle(who, far, given)
	far = metres(far, "circle")
	local o = options("circle", given, { run = "boolean", left = "boolean" })
	return around("circle", who, math.max(far - 0.7, 0), far + 0.7, o.left and -1 or 1, o.run)
end
function api.follow(who, far, given)
	far = metres(far, "follow", 2)
	local o = options("follow", given, RUN)
	return around("follow", who, 0, far, 0, o.run)
end
function api.flee(who, given)
	local o = options("flee", given, RUN)
	return around("flee", who, 60, 90, 0, o.run ~= false)
end
function api.walk(way, given)
	local o = options("walk", given, RUN)
	way = where(way, "walk")
	if not way then
		return false, "no target"
	end
	clear("walk")
	change.walk, change.run = { way = copy(way) }, o.run or false
	return true
end
function api.stop()
	clear("walk")
	change.walk, change.run = "stay", false
	return true
end
function api.face(thing)
	if thing == nil then
		change.face = "ahead"
	else
		change.face = target(thing, "face")
	end
	return true
end
-- Walking that ends.
local told = {} -- events of this look by name
local NO_WAY, LATE = "no way there", "took too long"
local function no_way()
	return if told.no_way.deep then NO_WAY .. ": deep water" else NO_WAY
end
-- How high a person or a thing is. A mere place has no height.
local function height_of(thing)
	local high = type(thing) == "table" and (rawget(thing, DATA) or thing).height
	return if mark(high) then high else nil
end
function api.go_to(thing, given)
	local o = options("go_to", given, { near = "number", run = "boolean", within = "number" })
	local at = where(thing, "go_to")
	if not at then
		return no("no target")
	end
	local high, began = height_of(thing), kit.now
	-- A thing may lie on a shelf, where only hands get close.
	local close = o.near or if high and type(thing.id) == "string" then 0.95 else 0.5
	local to = copy(at)
	change.walk, change.run = { to = { at = copy(to), near = close, height = high } }, o.run or false
	local blocker, met
	local ok, why = work("walk", o.within or 10, function()
		if told.blocked then
			blocker, met = told.blocked.by[DATA], kit.now
		end
		local now, up = where(thing, "go_to"), height_of(thing)
		if apart(now, to) > 0.5 or up and high and math.abs(up - high) > 0.5 then
			to, high = copy(now), up
			change.walk = { to = { at = copy(to), near = close, height = high } }
		elseif told.no_way and kit.now > began then
			return false, no_way()
		end
		-- The body stops at `close`; what it is told arrives a moment later.
		local level = not up or math.abs(me.height - up) < 1.5
		return level and apart(me.at, now) <= close + 0.3 or nil
	end, function()
		change.walk = "stay"
	end)
	if ok then
		return true
	elseif why == LATE and blocker and kit.now - met < 6 then
		why = (blocker.name or blocker.kind and "the " .. blocker.kind or "somebody") .. " is in the way"
	end
	return false, why
end

-- Hands.
local function free()
	change.hands = "free"
end
local function act(action, element, limit)
	local began, seen = kit.now, false
	local runes = element and me.runes[element] or 0
	return work("hands", limit, function()
		local passed, doing = kit.now - began, me.doing
		if told.broken and told.broken.what == action then
			return false, "broken"
		elseif told.done and told.done.what == action then
			return true
		elseif doing and doing.action == action and doing.since <= passed + 0.05 then
			seen = true
		elseif me.ghost then
			return false, GHOST
		elseif seen or element and me.runes[element] < runes then
			return true
		elseif told.out_of_runes and told.out_of_runes.element == element then
			return false, "out of runes"
		elseif told.refused then
			return false, "refused"
		elseif me.helpless then
			return false, "helpless"
		elseif passed > 1.6 then
			return false, "did not start"
		end
		return nil
	end, free)
end
local function known_spell(name, verb)
	local s = type(name) == "string" and SPELLS[name]
	if not s then
		local all = kit.names(SPELLS)
		fail(
			"There is no spell `" .. kit.show(name) .. "`." .. near(name, all) .. " " .. verb .. " knows: "
				.. table.concat(all, ", ")
		)
	end
	return s
end
local function level(value, verb)
	if value == nil then
		return 1
	end
	if value ~= 1 and value ~= 2 and value ~= 3 then
		fail("`runes` of " .. verb .. " is 1, 2 or 3, got " .. kit.show(value, 1) .. ".")
	end
	return value
end
-- A cast with more runes than practice allows goes out with fewer, and costs only those.
local function lacks_runes(element, runes)
	return me.runes[element] < me.costs[math.min(runes, me.most_runes[element])]
end
local function ready(name, s, runes)
	if me.ghost then
		return false, GHOST
	elseif lacks_runes(s.element, runes) then
		return false, "out of runes"
	elseif name == "guard" and me.broken then
		return false, "guard is broken"
	elseif s.page then
		local found = false
		for _, p in me.pages do
			found = found or p.spell == name
		end
		if not found then
			return false, "no page"
		end
	end
	local most = me.most_runes[s.element]
	if runes > most then
		return true, "only with runes = " .. most .. ", for more you need practice"
	end
	return true
end
function api.can_cast(name, runes)
	return ready(name, known_spell(name, "can_cast"), level(runes, "can_cast"))
end
function api.reach(name)
	return known_spell(name, "reach").reach
end
-- Would it hit one of mine? A rule of thumb, since everybody goes on walking.
function api.safe(name, thing)
	local s = known_spell(name, "safe")
	if s.element == "life" or s.element == "ward" then
		return true
	end
	local from, to = me.at, if s.round then me.at else where(thing, "safe")
	if not to then
		return false, "no target"
	end
	local x, y = to.x - from.x, to.y - from.y
	local long = x * x + y * y
	local splash = if s.round then s.reach + 0.4 elseif name == "strike" then 2.4 elseif name == "inferno" then 2.6 elseif name == "breath" then 1.9 else 1.3
	for _, p in sight.others do
		if (p.party or p.friend) and p ~= thing and not p.down and not p.ghost then
			local at = p.at
			local t = if long > 0 and name ~= "strike"
				then math.clamp(((at.x - from.x) * x + (at.y - from.y) * y) / long, 0, 1)
				else 1
			local beside = apart(at, { x = from.x + x * t, y = from.y + y * t })
			if apart(at, to) <= splash or beside < 0.9 then
				return false, p.name
			end
		end
	end
	return true
end
function api.cast(name, ...)
	local thing, given = ...
	local s = known_spell(name, "cast")
	local o = options("cast", given, { runes = "number", hold = "number", gather = "number" })
	local runes = level(o.runes, "cast")
	local at
	if thing ~= nil then
		if type(thing) == "table" and not rawget(thing, DATA) and (thing.runes or thing.hold or thing.gather) then
			fail("The second value of cast is the target. Write `cast(\"" .. name .. "\", who, { ... })`.")
		end
		if not where(thing, "cast") then
			return no("no target")
		end
		at = target(thing, "cast")
	elseif select("#", ...) == 0 or s.round or name == "guard" then
		at = "ahead"
	else
		return no("no target")
	end
	local ok, why = ready(name, s, runes)
	if not ok then
		return no(why)
	end
	local hold = math.clamp(o.hold or 0, 0, 30)
	change.hands = { cast = {
		spell = name, power = runes, at = at, hold = hold, gather = math.clamp(o.gather or 1, 0, 1),
	} }
	return act(name, s.element, hold + 6)
end
function api.strike(thing, given)
	local o = options("strike", given, { off = "boolean" })
	if me.ghost then
		return no(GHOST)
	elseif not where(thing, "strike") then
		return no("no target")
	end
	local off = o.off or false
	change.hands = { strike = { at = target(thing, "strike"), off = off } }
	local weapons = me.weapons or {}
	return act((if off then weapons.off else weapons.main) or "punch", nil, 5)
end
function api.block(thing)
	if me.ghost then
		return false, GHOST
	end
	clear("hands")
	change.hands = { block = { at = if thing == nil then "ahead" else target(thing, "block") } }
	return true
end
function api.let_go()
	clear("hands")
	free()
	return true
end

local tactics = {}
local serial = 0
local function intention(part, action, o, why, check)
	local owner, within = o.owner or action, o.within or 10
	if type(owner) ~= "string" or #owner == 0 or #owner > 64 then
		fail(action .. " needs an owner of 1 to 64 bytes.")
	elseif not mark(within) or within <= 0 then
		fail(action .. " needs positive seconds for `within`.")
	end
	serial += 1
	local r = { id = serial, owner = owner, action = action, began = kit.now,
		deadline = kit.now + within, status = "pending" }
	local job = { result = r, check = check }
	local function cancel(reason)
		if job.done then return false end
		if type(reason) ~= "string" or #reason == 0 or #reason > 200 then
			fail("cancel needs a reason of 1 to 200 bytes.")
		end
		finish(job, "cancelled", reason)
		if part == "walk" then api.stop() else api.let_go() end
		return true
	end
	local handle = table.freeze({
		id = serial,
		result = function()
			return if job.done then r else table.freeze(table.clone(r))
		end,
		wait = function()
			while not job.done do kit.pause() end
			return r
		end,
		cancel = cancel,
	})
	if why then
		finish(job, "rejected", why)
	else
		clear(part)
		slots[part] = job
	end
	return handle
end

function tactics.observe(who)
	if who == nil then return nil, "no target" end
	someone(who, "tactics.observe")
	local data = who[DATA]
	local seen = rawequal(people[data.id], who) and who.seen
	return { seen = seen, age = data.observed and math.max(0, view.time - data.observed),
		at = data.at and copy(data.at), down = data.down, name = data.name }
end

function tactics.threat(within)
	local horizon = metres(within, "tactics.threat", 1)
	local first, count = nil, 0
	for _, v in sight.spells do
		if v.owner ~= me and v.meets and v.meets <= horizon then
			count += 1
			if not first or v.meets < first.meets then first = v end
		end
	end
	if not first then return nil, "no predicted contact" end
	return { spell = first, seconds = first.meets, count = count, lag = view.lag,
		can_roll = me.can_roll, stamina = me.stamina }
end

local function unavailable(who)
	if me.ghost then return GHOST end
	if not who then return "no target" end
	if not rawequal(people[who.id], who) or not who.seen then return "out of sight" end
	if not up(who) then return "target down" end
end

local function move(action, who, near_by, far, given)
	local o = options(action, given, { owner = "string", within = "number", run = "boolean" })
	local run = o.run or false
	someone(who, action)
	local last, height
	local function route()
		last, height = copy(who.at), who.height
		change.walk = { to = { at = last, near = near_by, height = height } }
	end
	local function check(r)
		local why = unavailable(who)
		if why then return "failed", why end
		if told.blocked and told.blocked.by then
			local by = told.blocked.by[DATA]
			r.blocker = by.name or by.kind or "somebody"
		end
		if told.no_way then return "failed", no_way() end
		r.distance = apart(me.at, who.at)
		if far then
			r.status = if r.distance < near_by then "retreating"
				elseif r.distance > far then "approaching" else "holding"
		elseif r.distance <= near_by + 0.3 and math.abs(me.height - who.height) < 1.5 then
			return "completed"
		else
			r.status = "approaching"
			if apart(who.at, last) > 0.3 or who.height ~= height then route() end
		end
	end
	local why = unavailable(who)
	local h = intention("walk", action, o, why, check)
	if not why then
		change.run = run
		if far then
			change.walk = { around = { who = who.id, near = near_by, far = far, turn = 0 } }
		else
			route()
		end
	end
	return h
end
function tactics.approach(who, near_by, given)
	return move("approach", who, metres(near_by, "approach", 1), nil, given)
end
function tactics.space(who, near_by, far, given)
	if metres(far, "space") < metres(near_by, "space") then fail("space needs near <= far.") end
	return move("space", who, near_by, far, given)
end

function tactics.strike(who, reach, given)
	local o = options("tactics.strike", given, { owner = "string", within = "number", off = "boolean" })
	someone(who, "tactics.strike")
	reach = metres(reach, "tactics.strike")
	local off = o.off or false
	local weapons = me.weapons or {}
	local weapon = (if off then weapons.off else weapons.main) or "punch"
	local why = unavailable(who)
	if not why then
		if who.friend or who.party then why = "friendly target"
		elseif me.doing or me.rolling or me.helpless or slots.hands and not slots.hands.done then why = "busy"
		elseif apart(me.at, who.at) > reach then why = "out of reach" end
	end
	local function check(r, events)
		for _, e in events do
			if e.kind == "other_hurt" and e.by == me and e.who == who and kit.now - r.began >= view.lag then
				r.damage_seen = true
			end
		end
		if told.broken and told.broken.what == weapon then return "failed", "broken" end
		if told.done and told.done.what == weapon then return "completed" end
		if me.ghost then return "failed", GHOST end
		if me.doing and me.doing.action == weapon then
			r.status = "started"
		elseif r.status == "started" then
			return "unknown", "action ended without confirmation"
		elseif told.refused then
			return "rejected", told.refused.why or "refused"
		elseif who.friend or who.party then
			return "cancelled", "friendly target"
		elseif unavailable(who) then
			return "failed", unavailable(who)
		end
	end
	local h = intention("hands", "strike", o, why, check)
	if not why then change.hands = { strike = { at = { who = who.id }, off = off } } end
	return h
end
kit.optional.tactics = table.freeze(tactics)
function api.cast_on_me(element, given)
	if not ELEMENTS[element] then
		local all = kit.names(ELEMENTS)
		fail(
			"There is no element `" .. kit.show(element) .. "`." .. near(element, all) .. " Elements: "
				.. table.concat(all, ", ")
		)
	end
	local runes = level(options("cast_on_me", given, { runes = "number" }).runes, "cast_on_me")
	if me.ghost then
		return no(GHOST)
	elseif lacks_runes(element, runes) then
		return no("out of runes")
	elseif me.own_rest > 0 then
		return no("too soon")
	end
	once({ own = { element = element, power = runes } })
	kit.pause()
	return true
end

-- Work at trees, rocks and plants.
local function spot_at(at)
	for _, s in sight.spots do
		if apart(s.at, at) < 0.3 then
			return s
		end
	end
	return nil
end
-- Why nothing can be done there now.
local function useless(spot)
	if not spot then
		return "nothing to gather there"
	elseif not spot.ripe then
		return "not ripe"
	elseif me.skills[spot.skill].level < spot.level then
		return "needs " .. string.upper(string.sub(spot.skill, 1, 1)) .. string.sub(spot.skill, 2) .. " " .. spot.level
	elseif not spot.can and spot.tool then
		return "needs " .. (if spot.tool == "axe" then "an " else "a ") .. spot.tool
	end
	return nil
end
function api.gather(...)
	local thing, given = ...
	local o = options("gather", given, { run = "boolean", within = "number" })
	if me.ghost then
		return no(GHOST)
	end
	if select("#", ...) == 0 then
		thing = api.nearest("spot", huge, function(s)
			return s.ripe and s.can
		end)
	end
	local at = where(thing, "gather")
	if not at then
		return no("no target")
	end
	at = copy(at)
	local spot = spot_at(at)
	local why = useless(spot)
	if why then
		return no(why)
	end
	-- Close enough for hands and tools, however thick it is.
	local close = if spot.tool == nil or spot.tool == "sickle" then 0.8 else spot.radius + 0.55
	if apart(me.at, at) > close + 0.2 then
		local there, stuck = api.go_to(at, { near = close, run = o.run, within = o.within })
		if not there then
			return false, stuck
		end
		why = useless(spot_at(at))
		if why then
			return false, why
		end
	end
	clear("walk")
	change.walk, change.hands = "stay", { work = { at = at } }
	local began, seen, ended, hit, full = kit.now, false, nil, false, false
	local got, empty = false, nil
	local ok, reason = work("hands", 90, function()
		local here, refused = spot_at(at), told.refused and told.refused.why
		got = got or told.found ~= nil
		full = full or refused == "the pack is full"
		hit = hit or told.hurt ~= nil
		if me.working then
			seen, ended = true, nil
		elseif seen then
			ended = ended or kit.now
		end
		if here and not here.ripe then
			-- Others may work there too, and what I found can be told a moment later.
			empty = empty or kit.now
			if got then
				return true
			elseif kit.now - empty > view.lag + 0.2 then
				return false, "somebody else took it"
			end
		elseif me.ghost then
			return false, GHOST
		elseif not seen and refused then
			return false, refused
		elseif ended and kit.now - ended > view.lag + 0.2 then
			return false, if hit then "you were hit" else "interrupted"
		elseif not seen and kit.now - began > 1.6 then
			return false, if me.helpless then "helpless" else "did not start"
		end
		return nil
	end, free)
	if ok and full then
		return true, "the pack is full"
	end
	return ok, reason
end

local function harvest(verb, target, close, given)
	local o = options(verb, given, { run = "boolean", within = "number" })
	if me.ghost then
		return no(GHOST)
	elseif not target then
		return no("no target")
	elseif verb == "fish" and not table.find(me.worn, "I31") then
		return no("equip a fishing rod")
	end
	local at = where(target, verb)
	if not at then
		return no("no target")
	end
	if apart(me.at, at) > close + 0.3 then
		local there, stuck = api.go_to(target, { near = close, run = o.run, within = o.within })
		if not there then
			return false, stuck
		end
	end
	at = where(target, verb)
	if not at then
		return no("no target")
	end
	clear("walk")
	change.walk, change.hands = "stay", { work = { at = copy(at) } }
	local began, seen, ended = kit.now, false, nil
	return work("hands", 65, function()
		if told.found then
			return true, told.refused and told.refused.why
		elseif me.ghost then
			return false, GHOST
		elseif told.refused then
			return false, told.refused.why
		elseif me.working then
			seen = true
		elseif seen then
			ended = ended or kit.now
			if kit.now - ended > view.lag + 0.2 then
				return false, "interrupted"
			end
		elseif kit.now - began > 1.6 then
			return false, "did not start"
		end
		return nil
	end, free)
end
function api.fish(shoal, given)
	return harvest("fish", shoal or api.nearest("shoal"), 4.1, given)
end
function api.milk(cow, given)
	return harvest("milk", cow or api.nearest("animal", huge, function(a)
		return a.kind == "cow"
	end), 1.7, given)
end

-- Making things at stations.
local function known(thing, verb)
	local name = if type(thing) == "table" and not rawget(thing, DATA) then thing.item or thing.id else thing
	if type(name) ~= "string" then
		fail(verb .. " needs the name or the id of a thing, such as \"Iron bar\" or \"V04\", got " .. kit.show(thing, 1) .. ".")
	end
	local found = kit.book(name)
	if not found then
		fail("There is no thing called `" .. kit.show(name) .. "`. bellward://items has all names and ids.")
	end
	return found
end

local TRADE_ARGS = { invite = 1, accept = 0, cancel = 0, reveal = 0, confirm = 0,
	terms = 1, duel = 0, offer = 2, request = 2, deposit = 2, withdraw = 2 }
function kit.optional.trade(revision, action, ...)
	local t = me.trade
	if not t then return false, "trade unavailable" end
	if me.ghost then return false, GHOST end
	if revision ~= t.revision then return false, "stale revision" end
	if change.trade then return false, "already submitted" end
	if not TRADE_ARGS[action] or select("#", ...) ~= TRADE_ARGS[action] then
		return false, "invalid trade command"
	end
	local value, count = ...
	local op = action
	if action == "invite" then
		if not someone(value, "trade") or is_animal(value) or not value.seen or not value.life then
			return false, "no visible trader"
		end
		op = { invite = { who = value.id, life = value.life } }
	elseif action == "terms" then
		-- nil or false: an ordinary trade again.
		local rules
		if value then
			if type(value) ~= "table" then return false, "invalid rules" end
			rules = { weapons = true, magic = true, food = false, minutes = 3 }
			for k, v in value do
				if type(v) ~= type(rules[k]) then return false, "invalid rules" end
				rules[k] = v
			end
			local n = rules.minutes
			if not mark(n, 10) or n < 1 or n % 1 ~= 0 then return false, "invalid minutes" end
		end
		op = { terms = { rules = rules } }
	elseif TRADE_ARGS[action] == 2 then
		local minimum = if action == "offer" or action == "request" then 0 else 1
		if not mark(count, 65535) or count < minimum or count % 1 ~= 0 then return false, "invalid count" end
		if action == "request" then
			local item = type(value) == "string" and #value <= 64 and kit.book(value)
			if not item or item.id ~= value then return false, "invalid item id" end
			op = { request = { item = value, count = count } }
		else
			if not mark(value) or value < 0 or value % 1 ~= 0 then return false, "invalid slot" end
			local list = if action == "withdraw" then t.chest else t.pack
			for _, stack in list do
				if stack.slot == value and stack.count >= count then
					op = { [action] = { slot = value, count = count } }
					break
				end
			end
			if op == action then return false, "missing stack or insufficient quantity" end
		end
	end
	change.trade = { revision = revision, op = op }
	return true, "submitted"
end
function api.recipe(thing)
	return known(thing, "recipe").recipe
end
-- How many pieces the material in the pack is enough for, and what is missing for one.
local function enough(recipe)
	local most, lacks = 99, nil
	for _, need in recipe.needs do
		local has = if need.element then me.runes[need.element] else me.counts[need.item] or 0
		local pieces = has // need.count
		if pieces < 1 then
			lacks = lacks or "needs " .. need.count .. " " .. need.name
		end
		most = math.min(most, pieces)
	end
	return most, lacks
end
function api.make(thing, count, given)
	if type(count) == "table" and given == nil then
		count, given = nil, count
	end
	local o = options("make", given, { fire = "boolean", run = "boolean", within = "number" })
	local recipe = known(thing, "make").recipe
	local done = { made = 0, lost = 0 }
	local function not_now(why)
		kit.pause()
		return false, why, done
	end
	if count ~= nil and count ~= "all" and not (mark(count, 99) and count >= 1) then
		fail("make needs how many, from 1 to 99 or \"all\", got " .. kit.show(count, 1) .. ".")
	elseif me.ghost then
		return not_now(GHOST)
	elseif not recipe then
		return not_now("nobody knows how to make that")
	elseif me.skills[recipe.skill].level < recipe.level then
		return not_now("needs " .. string.upper(string.sub(recipe.skill, 1, 1)) .. string.sub(recipe.skill, 2) .. " " .. recipe.level)
	elseif recipe.tool and not table.find(me.tools, recipe.tool) then
		change.check_recipe = recipe.item
		return not_now("needs " .. (if recipe.tool == "axe" then "an " else "a ") .. recipe.tool)
	end
	local most, lacks = enough(recipe)
	local kind = recipe.station
	if o.fire then
		if kind ~= "stove" then
			return not_now("only dishes cook over a log fire")
		end
		kind = "log-fire"
		most = math.min(most, me.counts.U05 or 0)
		if most == 0 and not lacks then
			return not_now("needs 1 Log")
		end
	end
	if lacks then
		change.check_recipe = recipe.item
		return not_now(lacks)
	end
	count = if count == "all" then most else math.floor(count or 1)
	local station = api.nearest("station", huge, function(s)
		return s.kind == kind
	end)
	if not station then
		return not_now(NO_WAY)
	end
	local at = copy(station.at)
	if apart(me.at, at) > 0.9 or math.abs(me.height - station.height) > 1.5 then
		local there, stuck = api.go_to(station, { near = 0.6, run = o.run, within = o.within or 60 })
		if not there then
			return false, stuck, done
		end
	end
	clear("walk")
	change.walk, change.hands = "stay", { make = { item = recipe.item, count = count, at = at } }
	local began, seen, ended, hit, lies, reason = kit.now, false, nil, false, false, nil
	local ok, why = work("hands", 20 + count * recipe.seconds * 2, function()
		if told.made then
			done.made += 1
			lies = lies or told.made.lies == true
		end
		if told.lost then
			done.lost += 1
		end
		reason = told.refused and told.refused.why or reason
		hit = hit or told.hurt ~= nil
		if me.making then
			seen, ended = true, nil
		elseif seen then
			ended = ended or kit.now
		end
		if done.made + done.lost >= count then
			return true
		elseif me.ghost then
			return false, GHOST
		elseif not seen and reason then
			return false, reason
		elseif ended and kit.now - ended > view.lag + 0.2 then
			return false, reason or if hit then "you were hit" else "interrupted"
		elseif not seen and kit.now - began > 1.6 then
			return false, if me.helpless then "helpless" else "did not start"
		end
		return nil
	end, free)
	if ok and lies then
		why = "the pack is full"
	end
	return ok, why, done
end

local function manage(verb, animal, slot)
	if me.ghost then return no(GHOST) end
	local order = verb
	if verb ~= "whistle" and verb ~= "dismount" then
		if not is_animal(animal) then fail(verb .. " needs an animal.") end
		if not animal.seen then return no("out of sight") end
		if verb == "load" or verb == "unload" then
			if type(slot) ~= "number" or slot % 1 ~= 0 or slot < 1 or slot > 28 then
				fail(verb .. " needs a pack slot from 1 to 28.")
			end
			order = { [verb] = { animal.id, slot - 1 } }
		else
			order = { [verb] = animal.id }
		end
	end
	local before = me[DATA].mount_reply
	clear("walk")
	change.walk, change.hands = "stay", { mount = order }
	return work("hands", 5, function()
		if me[DATA].mount_reply ~= before then
			local why = me[DATA].mount_error
			return why == nil, why
		elseif me.ghost then
			return false, GHOST
		end
		return nil
	end, free)
end
function api.lasso(a) return manage("lasso", a) end
function api.ride(a) return manage("ride", a) end
function api.dismount() return manage("dismount") end
function api.whistle() return manage("whistle") end
function api.care(a) return manage("care", a) end
function api.feed(a) return manage("feed", a) end
function api.revive_mount(a) return manage("revive", a) end
function api.load_mount(a, slot) return manage("load", a, slot) end
function api.unload_mount(a, slot) return manage("unload", a, slot) end

-- Every circle has a tablet that is called after it.
local TABLET = " teleport tablet"
function api.teleport(name, who)
	local tablet = type(name) == "string" and kit.book(name .. TABLET)
	if not tablet then
		fail("teleport needs the name of a circle, such as \"Castle\", got " .. kit.show(name, 1) .. "." .. near(name, me.circles))
	elseif who ~= nil and who ~= "party" and who ~= "mounts" then
		fail("teleport takes \"mounts\", \"party\" or nothing after the circle, got " .. kit.show(who, 1) .. ".")
	elseif me.ghost then
		return no(GHOST)
	end
	local to, party = string.sub(tablet.name, 1, -#TABLET - 1), who == "party"
	clear("walk")
	change.walk, change.hands = "stay", { teleport = { to = to, party = party } }
	if who == "mounts" then change.hands = { caravan = to } end
	local began, seen, ended = kit.now, false, nil
	-- The game knows what it takes and what ends it.
	return work("hands", 60, function()
		local came, broke, refused = told.teleported, told.teleport_broke, told.refused
		if kit.now - began < view.lag then
			-- That is still about what was before this call.
			came, broke, refused = nil, nil, nil
		end
		-- An older cast can go on for a moment.
		local mine = me.teleporting
		if mine and mine.to == to and mine.party == party then
			seen, ended = true, nil
		elseif came and came.to == to then
			return true
		elseif came then
			return false, "you were taken along to the " .. came.to .. " circle"
		elseif me.ghost then
			return false, GHOST
		elseif refused and refused.why and not seen then
			return false, refused.why
		elseif broke and broke.to == to then
			return false, broke.why
		elseif seen then
			ended = ended or kit.now
		end
		if ended and kit.now - ended > view.lag + 0.4 then
			return false, "interrupted"
		elseif not seen and kit.now - began > 1.6 then
			return false, if me.helpless then "helpless" else "did not start"
		end
		return nil
	end, free)
end

-- Legs.
local function tumble(name, way)
	if me.ghost then
		return no(GHOST)
	elseif not way then
		return no("no target")
	elseif not me.can_roll then
		return no("cannot roll now")
	end
	once({ [name] = copy(way) })
	local began, seen = kit.now, false
	return work("legs", 3, function()
		if me.rolling then
			seen = true
		elseif seen then
			return true
		elseif kit.now - began > 1 then
			return false, "did not start"
		end
		return nil
	end)
end
function api.roll(way)
	return tumble("roll", where(way, "roll"))
end
function api.dash(way)
	return tumble("dash", where(way, "dash"))
end
function api.roll_away(thing)
	local at = where(thing, "roll_away")
	return tumble("roll", at and toward(at, me.at))
end
function api.roll_toward(thing)
	local at = where(thing, "roll_toward")
	return tumble("roll", at and toward(me.at, at))
end

-- Things.
local function id_of(item, verb)
	local id = if type(item) == "table" and not rawget(item, DATA) then item.id else item
	if type(id) ~= "string" then
		fail(verb .. " needs an item or its id, such as \"A03\", got " .. kit.show(item, 1) .. ".")
	end
	return id
end
local function carried(id)
	return me.counts[id] or 0
end
local FULL = "the pack is full"
local function refused(why)
	return told.refused ~= nil and told.refused.why == why
end
-- How many of a thing are on the body and the belt.
local function on_me(id)
	local n = 0
	for _, list in { me.worn or {}, me.belt } do
		for _, other in list do
			n += if other == id then 1 else 0
		end
	end
	return n
end
-- All of a thing that is mine. A bag and a book do not show ids, so any rune and any page counts.
local function mine(id)
	local n, sort = carried(id) + on_me(id), string.sub(id, 1, 1)
	if sort == "X" then
		n += #me.pages
	elseif sort == "R" then
		for _, runes in me.runes do
			n += runes
		end
	end
	return n
end
-- What was worn and is not any more.
local function replaced(before)
	local left, now = {}, table.clone(me.worn or {})
	for _, id in before do
		local at = table.find(now, id)
		if at then
			table.remove(now, at)
		else
			table.insert(left, id)
		end
	end
	return left
end
function api.pick_up(item)
	if me.ghost then
		return no(GHOST)
	end
	if item == nil then
		item = api.nearest("item")
		if item == nil then
			return no("no target")
		end
	end
	local id = id_of(item, "pick_up")
	-- Metres to the nearest one in sight, and how many there are.
	local function lying()
		local best, n = nil, 0
		for _, i in sight.items do
			if i.id == id then
				local far = apart(me.at, i.at)
				best = if best then math.min(best, far) else far
				n += 1
			end
		end
		return best, n
	end
	local first, before = lying()
	if not first then
		return no("not in view")
	end
	local worn, had, began = table.clone(me.worn or {}), mine(id), kit.now
	-- Since when it is out of sight, and since when it is at my feet.
	local lost, close = nil, nil
	once({ pick_up = id })
	local ok, why = work("legs", 11, function()
		local has, far = mine(id), lying()
		if has > had then
			return true
		end
		-- Runes may be spent on the way.
		had = has
		if told.no_way and kit.now > began then
			return false, no_way()
		elseif far and far < 1 and refused(FULL) then
			return false, FULL
		end
		lost = if far then nil else lost or kit.now
		close = if far and far < 0.7 then close or kit.now else nil
		if lost and kit.now - lost > 0.3 then
			return false, "not in view"
		elseif close and kit.now - close > 1 then
			-- One like it was worn, and the two changed places.
			if on_me(id) > 0 then
				return true
			end
			return false, "did not get it"
		end
		return nil
	end)
	if not ok then
		return false, why
	end
	local left, got = replaced(worn), kit.now
	-- The eyes are late. Whoever reached for it again now would take what lies beside it.
	while select(2, lying()) >= before and kit.now - got < 0.5 do
		kit.pause()
	end
	if #left > 0 then
		return true, left
	end
	return true
end
-- An item or its id, or runes by the name of their element.
local function goods(what, verb)
	if what == nil then
		fail(verb .. " needs an item, its id or an element, such as \"A03\" or \"fire\". What you carry is in `me.pack`, `me.belt`, `me.worn` and `me.runes`.")
	elseif ELEMENTS[what] then
		return { runes = what }
	end
	return { item = id_of(what, verb) }
end
local function how_many(count, verb)
	if count == nil then
		return 1
	elseif not (type(count) == "number" and count >= 1) then
		fail("The count of " .. verb .. " is a number from 1, got " .. kit.show(count, 1) .. ".")
	end
	return math.floor(math.min(count, 60000))
end
local NOTHING = "you have none"
local function has_some(what)
	if what.runes then
		return me.runes[what.runes] > 0
	end
	for _, list in { me.pack, me.worn or {}, me.belt } do
		for _, id in list do
			if id == what.item then
				return true
			end
		end
	end
	-- A page may be in the held book, which shows spells and not ids.
	return string.sub(what.item, 1, 1) == "X" and #me.pages > 0
end
local function let_fall(what, count)
	once({ drop = { what = what, count = count } })
	return work("legs", 3, function()
		local e = told.dropped
		if e then
			return e.count > 0, if e.count > 0 then nil else NOTHING
		end
		return nil
	end)
end
local function put_down(what, count)
	local ok, why = let_fall(what, count)
	if ok then
		return true, { item = told.dropped.item, count = told.dropped.count }
	end
	return false, why
end
function api.drop(what, count)
	what, count = goods(what, "drop"), how_many(count, "drop")
	if me.ghost then
		return no(GHOST)
	elseif not has_some(what) then
		return no(NOTHING)
	end
	return put_down(what, count)
end
function api.give(who, what, count, given)
	what, count = goods(what, "give"), how_many(count, "give")
	local o = options("give", given, { run = "boolean", within = "number" })
	if is_animal(who) then
		return no("that is an animal")
	elseif not someone(who, "give") then
		return no("no target")
	elseif me.ghost then
		return no(GHOST)
	elseif not has_some(what) then
		return no(NOTHING)
	end
	local there, why = api.go_to(who, { near = 1.2, run = o.run, within = o.within })
	if not there then
		return false, why
	elseif not who.seen then
		return false, "not in sight"
	end
	-- Turn first: it falls in front.
	change.face = target(who, "give")
	api.wait(0.3)
	local ok, dropped = put_down(what, count)
	change.face = "ahead"
	return ok, dropped
end
function api.put_on(item)
	local id = id_of(item, "put_on")
	if me.ghost then
		return no(GHOST)
	elseif carried(id) == 0 then
		return no("not in the pack")
	end
	once({ put_on = id })
	local ok, why = soon(function()
		return if table.find(me.worn or {}, id) then true else nil
	end)
	if ok == nil then
		return false, "it cannot be worn, or not while you swim"
	elseif ok then
		return true
	end
	return false, why
end
function api.take_off(item)
	local id = id_of(item, "take_off")
	local had = on_me(id)
	if me.ghost then
		return no(GHOST)
	elseif had == 0 then
		return no("you do not wear that")
	end
	once({ take_off = id })
	local ok, why = soon(function()
		if on_me(id) < had then
			return true
		elseif refused(FULL) then
			return false, FULL
		end
		return nil
	end)
	if ok == nil then
		return false, "did not work"
	elseif ok then
		return true
	end
	return false, why
end
function api.put_page(item)
	local id = id_of(item, "put_page")
	local had = carried(id)
	if me.ghost then
		return no(GHOST)
	elseif string.sub(id, 1, 1) ~= "X" then
		return no("that is no page")
	elseif had == 0 then
		return no("not in the pack")
	end
	once({ put_page = id })
	local ok, why = soon(function()
		if carried(id) < had then
			return true
		elseif refused("the book is full") then
			return false, "no book with room in your hand"
		end
		return nil
	end)
	if ok == nil then
		return false, "did not work"
	elseif ok then
		return true
	end
	return false, why
end
function api.hang(item)
	local id = id_of(item, "hang")
	if me.ghost then
		return no(GHOST)
	elseif carried(id) == 0 then
		return no("not in the pack")
	end
	once({ hang = id })
	local ok, why = soon(function()
		for _, hung in me.belt do
			if hung == id then
				return true
			end
		end
		return nil
	end)
	if ok == nil then
		return false, "not a tool"
	elseif ok then
		return true
	end
	return false, why
end
function api.eat(item)
	local food = known(item, "eat")
	local id = food.id
	if me.ghost then
		return no(GHOST)
	elseif food.recipe and food.recipe.health then
		if (me.meal or 0) >= food.recipe.health then
			return no("a meal as good or better is still at work")
		end
	elseif id < "T10" or id > "T25" then
		return no("that is no food")
	end
	local had = carried(id)
	if had == 0 then
		return no(NOTHING)
	end
	once({ drink_this = id })
	local ok, why = soon(function()
		return if carried(id) < had then true else nil
	end)
	return ok == true, if ok == nil then "did not work" else why
end
function api.drink(item)
	local id = if item == nil then nil else id_of(item, "drink")
	local hurt = me.health < me.most_health
	if me.ghost then
		return no(GHOST)
	elseif id == nil then
		if me.poisoned > 0 and carried("T04") > 0 then
			id = "T04"
		elseif hurt and carried("T01") > 0 then
			id = "T01"
		elseif carried("T03") > 0 and me.enduring == 0 and (me.stamina >= 50 or carried("T02") == 0) then
			id = "T03"
		elseif carried("T02") > 0 then
			id = "T02"
		elseif carried("T03") > 0 then
			return no("one is at work")
		else
			id = "T01"
		end
	elseif id ~= "T01" and id ~= "T02" and id ~= "T03" and id ~= "T04" then
		return no("that is no drink")
	end
	local had = carried(id)
	if had == 0 then
		return no(NOTHING)
	elseif id == "T01" and not hurt then
		return no("you are not hurt")
	elseif id == "T04" and me.poisoned == 0 then
		return no("you are not poisoned")
	end
	once({ drink_this = id })
	local ok, why = soon(function()
		return if carried(id) < had then true else nil
	end)
	if ok == nil then
		return false, "did not work"
	elseif ok then
		return true
	end
	return false, why
end

-- Death. The game does the walking, the tether and the time; these only pass the wish on.
local function while_ghost(which)
	if not me.ghost then
		return false, "you are alive"
	elseif me.ghost ~= which then
		return false, if which == "bound" then "you have already given up" else "give up first"
	end
	return true
end
function api.give_up()
	local ok, why = while_ghost("bound")
	if not ok then
		return no(why)
	end
	once("give_up")
	return work("legs", 6, function()
		if not me.ghost then
			return false, "you were revived"
		end
		return me.ghost == "free" or nil
	end)
end
-- The end of the lessons on the island in the sky.
function api.ring_bell()
	if me.ghost then
		return no(GHOST)
	elseif not me.to_learn then
		return no("the bell rings only for those who learn here")
	elseif #me.to_learn > 0 then
		return no("still to learn: " .. table.concat(me.to_learn, ", "))
	end
	once("ring_bell")
	local ok, why = soon(function()
		if not me.to_learn then
			return true
		elseif told.refused then
			return false, told.refused.why
		end
		return nil
	end)
	if ok == nil then
		return false, "did not work"
	end
	return ok, why
end
function api.stay_bound()
	local ok, why = while_ghost("bound")
	if not ok then
		return no(why)
	end
	once("stay_bound")
	kit.pause()
	return true
end
function api.rise()
	local ok, why = while_ghost("free")
	if not ok then
		return no(why)
	end
	change.walk = "rise"
	return work("walk", 600, function()
		return not me.ghost or nil
	end, function()
		change.walk = "stay"
	end)
end

-- Friends and party. The game keeps them by name and says in every view how they stand.
local function bond(what)
	change.bonds = change.bonds or {}
	if #change.bonds >= 50 then
		return false, "too many at once"
	end
	table.insert(change.bonds, what)
	return true
end
-- The name of a person or a name itself, or nil and why not.
local function called(who, verb)
	local name = who
	if who == nil then
		return nil, "no target"
	elseif is_animal(who) then
		return nil, "that is an animal"
	elseif type(who) ~= "string" then
		if who ~= me then
			someone(who, verb)
		end
		name = who.name
	end
	if name == nil or name == "" then
		return nil, "no name"
	elseif name == me.name then
		return nil, "that is you"
	elseif #name > 40 then
		return nil, "no such name"
	end
	return name
end
function api.befriend(who)
	local name, why = called(who, "befriend")
	if not name then
		return false, why
	end
	friends[name] = true
	return bond({ befriend = name })
end
function api.unfriend(who)
	local name, why = called(who, "unfriend")
	if not name then
		return false, why
	end
	friends[name] = nil
	return bond({ unfriend = name })
end
function api.invite(who)
	local name, why = called(who, "invite")
	if not name then
		return false, why
	end
	local p = if type(who) == "string" then api.person(who) else who
	if not p or not p.seen then
		return false, "not in sight"
	elseif me.ghost and not p.ghost then
		return false, GHOST
	elseif party[name] then
		return false, "already in your party"
	elseif invited[name] then
		return false, "already invited"
	end
	invited[name] = true
	return bond({ invite = name })
end
function api.join(who)
	local name, why = called(who, "join")
	if not name then
		return false, why
	elseif not table.find(view.invited_by or {}, name) then
		return false, "no invitation"
	end
	return bond({ join = name })
end
function api.leave_party()
	if next(party) == nil then
		return false, "no party"
	end
	party = {}
	return bond("leave")
end

-- Words.
local function speak(word)
	change.say = change.say or {}
	if #change.say >= 3 then
		return false
	end
	table.insert(change.say, word)
	return true
end
-- The game speaks no more texts than these in so many seconds.
local TEXTS, TEXT_TIME = 4, 8
local texts = {}
local function speak_text(word)
	while texts[1] and kit.now - texts[1] > TEXT_TIME do
		table.remove(texts, 1)
	end
	if #texts >= TEXTS or not speak(word) then
		return false, "too much"
	end
	table.insert(texts, kit.now)
	return true
end
local function short_text(value)
	local text = string.sub(kit.show(value), 1, 200)
	-- Never end in the middle of a letter.
	while #text > 0 and not utf8.len(text) do
		text = string.sub(text, 1, -2)
	end
	return text
end
-- A script does not talk. What it wants to say wakes its author, who finds the words. People of the
-- game have no author, so theirs may. The game checks that too.
local SAY_TIME = 60
local wanted
function api.say(value)
	if me.voice then
		return speak_text({ text = short_text(value) })
	end
	if not wanted or kit.now - wanted >= SAY_TIME then
		wanted = kit.now
		api.ask("your script wants to say: " .. short_text(value))
	end
	return false, "only you can talk, with the tool `say`"
end
function api.tell_party(value, thing)
	if next(party) == nil then
		return false, "no party"
	end
	local at = where(thing, "tell_party")
	return speak_text({ party = { text = short_text(value), at = at and copy(at) } })
end
local CALLS = { attack = true, coming = true, help = true }
function api.call_out(word, thing)
	if not CALLS[word] then
		fail("call_out knows: attack, coming, help. Got " .. kit.show(word, 1) .. "." .. near(word, kit.names(CALLS)))
	end
	if word == "help" then
		speak({ help = copy(where(if thing == nil then me else thing, "call_out")) })
	elseif someone(thing, "call_out") then
		speak({ [word] = thing.id })
	else
		return false, "no target"
	end
	return true
end

-- The host's side ----------------------------------------------------------
local function event(e)
	-- `risen` gives a name, all others give an id.
	if type(e.by) == "number" then
		e.by = body(e.by)
	end
	if e.id ~= nil then
		e.who, e.id = body(e.id), nil
	end
	if e.kind == "said" and type(e.word) == "table" then
		local word, value = next(e.word)
		if word == "text" then
			e.text, e.word = value, nil
		elseif word == "party" then
			e.text, e.word, e.party = value.text, nil, true
			e.place = value.at and setmetatable(value.at, POINT)
		elseif word == "help" then
			e.word, e.at = word, setmetatable(value, POINT)
		else
			e.word, e.who = word, body(value)
		end
	end
	return e
end
local KEEP = 100 -- people remembered
local function make_room()
	local count, oldest = 0, nil
	for id, p in people do
		count += 1
		local last = p[DATA].last
		if not seen_now[id] and (not oldest or last < people[oldest][DATA].last or last == people[oldest][DATA].last and id < oldest) then
			oldest = id
		end
	end
	if count > KEEP and oldest then
		people[oldest], parted[oldest] = nil, people[oldest]
	end
end
-- When somebody leaves the world, another one can get the number. Whoever is kept under it stays
-- as it was, and out of sight.
local function someone_new(id, name, life)
	local p = people[id] or parted[id]
	local was = p and p[DATA].name
	if was ~= nil and was ~= name or life and p and p[DATA].life and life ~= p[DATA].life then
		kit.forget(id)
	end
end
-- The game knows it at once, a look only when the next one comes into sight.
function kit.forget(id)
	people[id], parted[id] = nil, nil
end
-- A new look: the view and what happened, each event with its name in `kind`.
function kit.look(new, events)
	view = new
	sight[DATA] = { time = new.time, lag = new.lag }
	me[DATA] = new.me
	setmetatable(new.me.runes, RUNES)
	setmetatable(new.me.most_runes, RUNES)
	setmetatable(new.me.skills, SKILLS)
	setmetatable(new.me.belt, BELT)
	seen_now = {}
	for _, p in new.others or {} do
		seen_now[p.id] = true
		p.last, p.friend, p.party = kit.now, nil, nil
		p.observed = new.time - new.lag
		someone_new(p.id, p.name, p.life)
		body(p.id)[DATA] = p
	end
	for _, p in new.animals or {} do
		seen_now[p.id] = true
		p.last = kit.now
		p.observed = new.time - new.lag
		body(p.id, animal_meta)[DATA] = p
	end
	for _, p in new.known or {} do
		if p.animal then
			body(p.id, animal_meta)[DATA].kind = p.animal
		else
			someone_new(p.id, p.name)
			body(p.id)[DATA].name = p.name
		end
	end
	friends, party, invited = has(new.friends or {}), has(new.party or {}), has(new.invited or {})
	make_room()
	told = {}
	for _, e in events do
		told[e.kind] = e
		event(e)
	end
	-- Whoever stays for a talk loses no time on the way.
	if me.talking and slots.walk and not slots.walk.result then
		slots.walk.began += kit.now - (kit.looked or kit.now)
	end
	kit.looked = kit.now
	for _, part in ORDER do
		local job = slots[part]
		if job and job.result then
			local status, why
			if kit.now >= job.result.deadline then
				status, why = "expired", LATE
			else
				status, why = job.check(job.result, events)
			end
			if status then
				finish(job, status, why)
				if part == "walk" then api.stop() else api.let_go() end
			end
		elseif job and not job.done then
			local ok, why = job.check()
			if ok == nil and kit.now - job.began > job.limit then
				ok, why = false, LATE
				if job.quit then
					job.quit()
				end
			end
			if ok ~= nil then
				job.done, job.ok, job.why = true, ok, why
			end
		end
	end
	for _, e in finished do table.insert(events, e) end
	table.clear(finished)
	return events
end
-- What changed since the last time, or nil. A new script starts with a body at rest.
change = { walk = "stay", run = false, face = "ahead", hands = "free" }
function kit.out()
	if next(change) == nil then
		return nil
	end
	local ready_now = change
	change = {}
	return ready_now
end
