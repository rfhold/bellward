-- At the open gate of the Old Bell. The game writes `cfg` above this: name, post, looks, hello, folk.
local POST, LOOKS = place(cfg.post.x, cfg.post.y), place(cfg.looks.x, cfg.looks.y)
local greeted = {}

while true do
	if me.ghost then
		wait(2)
	elseif distance(POST) > 0.8 then
		go_to(POST, { near = 0.4, within = 10 })
	else
		local near = nearest("person", 7, function(p)
			return not cfg.folk[p.name] and not p.ghost
		end)
		face(near or LOOKS)
		if near and (not greeted[near.name] or view.time - greeted[near.name] > 1800) then
			greeted[near.name] = view.time
			say(cfg.hello)
		end
		wait(0.4)
	end
end
