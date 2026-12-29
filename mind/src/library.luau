-- The part of Lua a script gets, made safe, and the words that schedule. Knows nothing of the game.
-- Every function of the machine that works long in one step is given a limit here.
local near_name, WORDS_MOST = ...
local kit = { now = 0 }
local api = {}
kit.api = api

local yield, info = coroutine.yield, debug.info
local raw_error, raw_pairs, raw_tostring = error, pairs, tostring
local format, rep, concat = string.format, string.rep, table.concat

local TEXT = 10000 -- bytes a text function takes or makes
local LIST = 2000 -- values of one list function

-- The author's line is found by the host.
local function fail(message)
	raw_error(message, 0)
end
local function near(word, names)
	local best = near_name(raw_tostring(word), names)
	return best and " Did you mean `" .. best .. "`?" or ""
end
local function kind(value)
	return value == nil and "nil" or "a " .. type(value)
end
local function names(list)
	local all = {}
	for name in raw_pairs(list) do
		all[#all + 1] = name
	end
	table.sort(all)
	return all
end
kit.fail, kit.near, kit.kind, kit.names = fail, near, kind, names

-- What a value holds, in short, and never an address.
local show
local function plain(value, inside)
	local t = type(value)
	if t == "string" then
		local text = #value > 200 and string.sub(value, 1, 200) .. "..." or value
		return inside and '"' .. text .. '"' or text
	elseif t == "number" then
		if value == math.floor(value) or value ~= value then
			return raw_tostring(value)
		end
		return raw_tostring(tonumber(format("%.4g", value)))
	elseif t == "table" then
		return show(value, inside)
	elseif t == "function" then
		return "function"
	end
	return raw_tostring(value)
end
function show(value, depth)
	depth = depth or 0
	local meta = getmetatable(value)
	if type(meta) == "table" and type(rawget(meta, "__named")) == "function" then
		return meta.__named(value)
	elseif type(meta) == "string" and kit.named[meta] then
		return kit.named[meta](value)
	end
	if depth > 2 then
		return "{...}"
	end
	local parts, n = {}, #value
	for key, v in next, value do
		if #parts >= 20 then
			parts[#parts + 1] = "..."
			break
		end
		local text = plain(v, depth + 1)
		if type(key) == "number" and key >= 1 and key <= n then
			parts[#parts + 1] = text
		elseif type(key) == "string" then
			parts[#parts + 1] = key .. " = " .. text
		else
			parts[#parts + 1] = "[" .. plain(key, 3) .. "] = " .. text
		end
	end
	return #parts == 0 and "{}" or "{ " .. concat(parts, ", ") .. " }"
end
kit.named = {}
kit.show = plain

-- Texts.
local function text(value, name)
	if type(value) == "number" then
		value = raw_tostring(value)
	elseif type(value) ~= "string" then
		fail(name .. " needs a text, got " .. kind(value))
	end
	if #value > TEXT then
		fail(name .. " takes texts of up to " .. TEXT .. " bytes, this one has " .. #value)
	end
	return value
end
local str = {}
for _, name in { "len", "sub", "lower", "upper", "reverse", "byte" } do
	local run = string[name]
	str[name] = function(s, ...)
		return run(text(s, "string." .. name), ...)
	end
end
str.char = string.char
local function pattern(s, p, name)
	s, p = text(s, name), text(p, name)
	if #s * #p > 1000000 then
		fail(name .. " has too much to compare")
	end
	return s, p
end
function str.find(s, p, ...)
	s, p = pattern(s, p, "string.find")
	return string.find(s, p, ...)
end
function str.match(s, p, ...)
	s, p = pattern(s, p, "string.match")
	return string.match(s, p, ...)
end
function str.gmatch(s, p)
	s, p = pattern(s, p, "string.gmatch")
	return string.gmatch(s, p)
end
function str.gsub(s, p, by, most)
	s, p = pattern(s, p, "string.gsub")
	if type(by) == "string" and (#s + 1) * #by > 1000000 then
		fail("string.gsub would make a text that is too long")
	end
	return string.gsub(s, p, by, most)
end
function str.split(s, by)
	s, by = pattern(s, by or ",", "string.split")
	return string.split(s, by)
end
function str.rep(s, n)
	s = text(s, "string.rep")
	if type(n) ~= "number" then
		fail("string.rep needs a number, got " .. kind(n))
	end
	if n > TEXT or #s * n > TEXT then
		fail("string.rep makes texts of up to " .. TEXT .. " bytes")
	end
	return rep(s, n)
end
function str.format(s, ...)
	s = text(s, "string.format")
	local n = select("#", ...)
	if n > 50 then
		fail("string.format takes up to 50 values")
	end
	local values = { ... }
	for i = 1, n do
		local v = values[i]
		if type(v) == "string" then
			text(v, "string.format")
		elseif type(v) ~= "number" and type(v) ~= "nil" then
			values[i] = plain(v)
		end
	end
	return format(s, unpack(values, 1, n))
end
local utf = {}
for _, name in { "len", "codepoint", "offset", "codes" } do
	local run = utf8[name]
	utf[name] = function(s, ...)
		return run(text(s, "utf8." .. name), ...)
	end
end
utf.char, utf.charpattern = utf8.char, utf8.charpattern

-- Lists.
local function list(value, name)
	if type(value) ~= "table" then
		fail(name .. " needs a table, got " .. kind(value))
	end
	return value
end
local function few(n, name)
	if type(n) ~= "number" then
		fail(name .. " needs a number, got " .. kind(n))
	end
	if not (n <= LIST) then
		fail(name .. " takes up to " .. LIST .. " values at once")
	end
end
local tab = {
	insert = table.insert,
	remove = table.remove,
	find = table.find,
	clear = table.clear,
	freeze = table.freeze,
	isfrozen = table.isfrozen,
	clone = table.clone,
	maxn = table.maxn,
	pack = table.pack,
}
function tab.concat(t, by, from, to)
	list(t, "table.concat")
	from, to = from or 1, to or #t
	few(to, "table.concat")
	few(to - from, "table.concat")
	return concat(t, by and text(by, "table.concat"), from, to)
end
function tab.create(n, v)
	few(n, "table.create")
	return table.create(n, v)
end
function tab.move(a, from, to, at, b)
	few(to, "table.move")
	few(to - from, "table.move")
	few(at, "table.move")
	return table.move(a, from, to, at, b)
end
function tab.unpack(t, from, to)
	list(t, "unpack")
	from, to = from or 1, to or #t
	few(to, "unpack")
	few(to - from, "unpack")
	return unpack(t, from, to)
end
local function less(a, b)
	return a < b
end
function tab.sort(t, before)
	list(t, "table.sort")
	-- With a function the machine counts steps, without one it does not.
	table.sort(t, before or less)
end

local num = table.clone(math)
num.randomseed = nil

-- What does not look at anything outside.
for _, name in
	{ "assert", "ipairs", "next", "pairs", "pcall", "rawequal", "rawget", "rawlen", "rawset",
		"select", "setmetatable", "getmetatable", "tonumber", "type", "typeof", "xpcall" }
do
	api[name] = getfenv()[name]
end
function api.tonumber(value, base)
	if type(value) == "string" and #value > 100 then
		return nil
	end
	if base == nil then
		return tonumber(value)
	end
	return tonumber(value, base)
end
function api.tostring(value)
	if type(value) == "number" or type(value) == "string" then
		return raw_tostring(value)
	end
	return plain(value)
end
function api.error(value, level)
	if type(value) ~= "string" then
		value = plain(value)
	end
	level = level or 1
	raw_error(value, level == 0 and 0 or level + 1)
end
api.unpack = tab.unpack
api.string, api.table, api.math, api.utf8, api.bit32 = str, tab, num, utf, table.clone(bit32)

-- Lines for the author.
local lines, asks, asked = {}, {}, {}
kit.lines, kit.asks = lines, asks
function api.print(...)
	if #lines >= WORDS_MOST then
		return
	end
	local parts = {}
	for i = 1, math.min(select("#", ...), 20) do
		parts[i] = plain((select(i, ...)))
	end
	lines[#lines + 1] = string.sub(concat(parts, " "), 1, 200)
end
function api.ask(value)
	local words = string.sub(plain(value), 1, 200)
	local before = asked[words]
	if #asks >= 5 or before and kit.now - before < 30 then
		return
	end
	local n = 0
	for k, at in raw_pairs(asked) do
		n += 1
		if kit.now - at >= 30 then
			asked[k] = nil
		end
	end
	if n < 50 then
		asked[words] = kit.now
		asks[#asks + 1] = words
	end
end

-- Time.
local function seconds(value, name)
	if type(value) ~= "number" or value ~= value then
		fail(name .. " needs seconds as a number, got " .. (value ~= value and "0/0" or kind(value)))
	end
	return math.max(value, 0)
end
kit.seconds = seconds
function api.time()
	return kit.now
end
function api.wait(value)
	yield(seconds(if value == nil then 0 else value, "wait"))
end
-- Until the next look.
function kit.pause()
	yield(0)
end

-- Handlers. The host takes them out of `made`.
local made, count = {}, 0
kit.made = made
local function add(kind_of, name, run, value)
	if type(run) ~= "function" then
		fail(
			kind_of
				.. " needs a function as its last value, got "
				.. kind(run)
				.. ". Write `function() ... end` around what it should do."
		)
	end
	if count >= 64 then
		fail("More than 64 handlers. Put `on`, `every` and `when` at the top, not into a loop or a handler.")
	end
	count += 1
	made[#made + 1] = { kind = kind_of, name = name, run = run, value = value }
end
-- The prelude puts the names of the game's events here, and what to say about old words.
kit.events, kit.gone_events, kit.gone = {}, {}, {}
-- Earlier scripts may already use these names for globals.
kit.optional = {}
setmetatable(api, {
	__index = function(_, name)
		if kit.gone[name] then
			fail(kit.gone[name])
		end
		return kit.optional[name]
	end,
})
function api.on(name, run)
	if type(name) ~= "string" or not kit.events[name] then
		if kit.gone_events[name] then
			fail(kit.gone_events[name])
		end
		local all = names(kit.events)
		fail("There is no event `" .. plain(name) .. "`." .. near(name, all) .. " Events: " .. concat(all, ", "))
	end
	add("on", "on " .. name, run, name)
end
function api.every(gap, run)
	gap = math.max(seconds(gap, "every"), 0.1)
	add("every", "every " .. plain(gap), run, gap)
end
function api.when(condition, run)
	if type(condition) ~= "function" then
		fail(
			"when needs a function as its first value, got "
				.. kind(condition)
				.. ". Write `when(function() return me.health < 35 end, function() ... end)`."
		)
	end
	add("when", "when", run, condition)
end
function kit.checker(condition)
	while true do
		yield(not not condition())
	end
end

-- The author's lines of a thread that stopped, innermost first.
function kit.trace(thread)
	local found = {}
	for level = 0, 400 do
		local source, line, name = info(thread, level, "sln")
		if not source or #found >= 12 then
			break
		end
		if source == "script" and line > 0 then
			found[#found + 1] = { line = line, name = name or "" }
		end
	end
	return found
end

-- The place where the names of a script live. Its own names go in, ours cannot be replaced.
function kit.room(state)
	local env = { state = state }
	return setmetatable(env, {
		__index = api,
		__newindex = function(t, name, value)
			if rawget(api, name) ~= nil then
				fail("`" .. raw_tostring(name) .. "` is built in. Choose another name for your own value.")
			end
			rawset(t, name, value)
		end,
		__metatable = "locked",
	})
end
-- The names for "did you mean".
function kit.known()
	local all = names(api)
	for name in raw_pairs(kit.optional) do
		all[#all + 1] = name
	end
	for _, lib in { "string", "table", "math", "utf8", "bit32" } do
		for name in raw_pairs(api[lib]) do
			all[#all + 1] = lib .. "." .. name
		end
	end
	all[#all + 1] = "state"
	return all
end
function kit.close()
	getmetatable("").__index = str
	for _, lib in { str, tab, num, utf, api.bit32 } do
		table.freeze(lib)
	end
end
return kit
