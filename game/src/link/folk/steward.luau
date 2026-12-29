-- The steward of the Oath Ring. The game writes `cfg` above this: name, post, looks, hello, says.
-- It only explains. The rules themselves are in the game, so nobody can talk their way round them.
local POST, LOOKS = place(cfg.post.x, cfg.post.y), place(cfg.looks.x, cfg.looks.y)
local PAUSE = 4 -- seconds between two lines
local AGAIN = 1800 -- until somebody hears it all once more
local visits = {} -- by name: { line, at }
table.insert(cfg.says, 1, cfg.hello)

local function visitor(p)
	return not cfg.folk[p.name] and not p.ghost and not p.down
end
on("said", function(e)
	if not e.text or not e.by or e.party or cfg.folk[e.by.name] or distance(e.by) > 6 then
		return
	end
	local text, v = string.lower(e.text), visits[e.by.name]
	local asks = string.find(text, "?", 1, true) or string.find(text, string.lower(cfg.name), 1, true)
	if asks and v and v.line > #cfg.says and view.time - v.at > 15 then
		v.line = 2
	end
end)

while true do
	if me.ghost then
		wait(2)
	elseif distance(POST) > 0.8 then
		go_to(POST, { near = 0.4, within = 10 })
	else
		local near = nearest("person", 5, visitor)
		face(near or LOOKS)
		if near then
			local v = visits[near.name]
			if not v or v.line > #cfg.says and view.time - v.at > AGAIN then
				v = { line = 1, at = -PAUSE }
				visits[near.name] = v
			end
			if v.line <= #cfg.says and view.time - v.at >= PAUSE then
				v.at = view.time
				say(cfg.says[v.line])
				v.line += 1
			end
		end
		wait(0.5)
	end
end
