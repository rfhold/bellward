-- What pupils on the island hear: `cfg.lessons` has one line for each step taught here, and `done`.
local AGAIN = 20 -- seconds without a step ahead until the line comes again, then twice as long
local PAUSE = 3.5 -- seconds between two lines
local heard = {} -- by pupil: { step, at, again }
local last = -PAUSE

local function pupil(p)
	return p.pupil and not p.ghost and not p.down
end
local function open(p, step)
	return table.find(p.to_learn or {}, step) ~= nil
end
local function turn(p)
	for _, step in p.to_learn or {} do
		if cfg.lessons[step] then
			return step
		end
	end
	return "done"
end
-- Says the one line that somebody near needs most. Returns its step, and for whom.
local function teach(far)
	if not cfg.school or view.time - last < PAUSE then
		return nil
	end
	for _, p in view.others do
		if pupil(p) and distance(p) < far then
			local step, h = turn(p), heard[p.name]
			if not h and step == "done" then
				-- It came back with all of this behind it.
				heard[p.name] = { step = step, at = view.time, again = AGAIN }
			elseif not h then
				heard[p.name] = { step = "", at = view.time, again = AGAIN }
				last = view.time
				face(p)
				say(cfg.hello)
				return nil
			elseif h.step ~= step or step ~= "done" and view.time - h.at > h.again then
				local new = h.step ~= step
				last = view.time
				face(p)
				if step == "done" and #(p.to_learn or {}) == 0 then
					say("That was the last lesson. Go and ring the great bell.")
				else
					say(cfg.lessons[step])
				end
				-- Everybody near with the same step has heard it too.
				for _, q in view.others do
					local k = heard[q.name]
					if pupil(q) and distance(q) < far and turn(q) == step and (k or q.name == p.name) then
						local same = k and k.step == step
						heard[q.name] = { step = step, at = view.time, again = if same then k.again * 2 else AGAIN }
					end
				end
				return if new then step else nil, p
			end
		end
	end
	return nil
end
on("said", function(e)
	if cfg.school and e.text and e.by and not e.party and e.by.pupil and distance(e.by) < 6 then
		-- Whoever asks hears it again.
		local h = heard[e.by.name]
		if h and string.find(e.text, "?", 1, true) and view.time - h.at > 8 then
			h.step = ""
		end
	end
end)
