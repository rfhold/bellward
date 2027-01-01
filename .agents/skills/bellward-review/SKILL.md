---
name: bellward-review
description: How to take pictures of Bellward and judge visual work with fresh eyes - before and after pictures, film strips of a spell, a target picture, a separate critic, scores and a stop rule. Use before and after every visual change to effects, models, areas, shaders or filters, and whenever someone asks "does this look good", "compare" or "show me".
---

# Review of visual work

The one who built it sees what they meant. A second pair of eyes sees what is there. So the critic is always a
fresh agent that gets pictures and the goal, not the code or the builder's notes.

## Take pictures

From the repository root, without opening a window:

```sh
RANGE_CAPTURE=/tmp/opencode/look/fire GROUNDS_SEQUENCE="Fire,60,0.7" BEVY_ASSET_ROOT=game \
  timeout 200 game/target/release/range
```

One numbered png for each tick. `GROUNDS_SEQUENCE` takes `name,frames,zoom,yaw,overlay`, separated by `;`.
`GROUNDS_LAST=1` keeps only the last picture of each scene, `GROUNDS_SIZE=2560x1440` sets the size.
Scenes are listed in `game/README.md`.

- Give pictures new names for each round, and keep the "before" set.
- After a shader change run it twice; the first run misses pieces while shaders compile.
- Never use the player's running window or saved worlds for this.
- Judge at play zoom first. Some faults grow with the picture and do not show close up.
- Look at pictures in a row, of the gathering as well as the hit. Stills hide shivering, warping and frozen cloth.
- Compare with today's look before accepting. New is not better by itself.

## What to show

| Work | Pictures |
| --- | --- |
| Spell | Just before contact, contact, then 2, 4, 8, 15 and 30 pictures later, half way, near the end. Also five in a row, to see movement. Once at play zoom and once close. |
| Model | Play zoom beside a person and a neighbor, four directions, once filled with one color |
| Area | Three spots on the main path, four directions, one far view |
| Renderer | The same fixed set every time: meadow, lamp-lit town, cave, a fight with fire, arcane and healing |

Add a grey version (`magick in.png -colorspace Gray out.png`). Good work still reads in it.

Pictures cannot show stutter, rhythm or feel. Say so, and let the user play it.

## Target

Agree on what "better" means before building. Use the user's own words, plus one or both of:

- Pictures of the real thing, such as fire, ice or old masonry, and work of ours the user has approved, each with
  one sentence on what to take from it.
- A painted-over or generated picture that begins with our own screenshot, keeps its camera and layout, and looks
  like a real picture from the game. Generate one only when the user wants that.

## Brief for the critic

Give it the target, "before" and "after" with neutral names, the user's words, and this list. Ask for a score
from 0 to 3 for each line, what it saw that led to the score, and the one change that would help most.

| Question | Applies to |
| --- | --- |
| Can you tell at once what it is? | all |
| Does the eye go to the right spot? | all |
| Light, middle and dark parts clearly apart? | all |
| Does it look made by the same hand as its surroundings? | all |
| Does it touch and light its surroundings? | all |
| Is the peak short and the ending designed? | spell |
| Do shapes change, or only grow and fade? | spell |
| Does it move like its substance? | spell |
| Does the size match what the rules do? | spell |
| Is the way forward clear? | area |

0 missing, 1 weak, 2 works, 3 excellent. Anything below 2 gets another round.

Ask it as well: "Which of the two would you ship?" without saying which is new. If it picks the old one, stop
and think again instead of polishing.

## Rounds

One main fix for each round, about three rounds. Then the user decides, even if scores are high. Critics misjudge
too: they like contrast and detail, and they miss faults hidden by a good angle. That is why several angles are
fixed in advance.

Report to the user: before and after side by side, what still looks weak, what it costs in frame time.
For a spell or a movement, send an mp4 (h264, yuv420p). Link the file itself as a plain markdown link with its
full path, `[beam.mp4](/full/path/beam.mp4)`, so that one click opens it. A folder, a `file://` address or a local
server does not work for the user.

For a new look, show a short test first, before polish and full checks. A wrong direction then costs little.

What the user corrects goes back into these skills as a rule with its reason.
