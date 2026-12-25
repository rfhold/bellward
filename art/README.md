# Model sources

Every item and character in the game is built from the scripts in this folder.
The finished models are in `../game/assets`, so you need this folder only to change one.

## Build

    ./build.sh          # build everything here
    ./build.sh --game   # also copy the result into ../game/assets

It needs Blender 5.3, uv and python3 on the path. `uv` downloads fixed versions of numpy, scipy and Pillow on the first run.
Output of each step goes to `log/`.
After a build, `python3 ../game/tools/bring_in_models.py` copies the result too.

To build one model:

    blender -b -t 1 --factory-startup --python-exit-code 1 -P models/A01/build.py
    bash humans/potter/build.sh

L01 to L05 need a second step after `build.py`: `models/_groups/greaves/bootcut.py ID`, run through uv with numpy. `build.sh` does it for you.

## Folders

| Folder | Contents |
| --- | --- |
| `models/ID` | One item: `build.py` makes the shape, `item.json` holds its name, slot and hand position |
| `models/_groups` | Code shared by a family of items |
| `humans` | The six humans. `NOTES.md` lists the regions the game switches on and off |
| `integration/fit/armor` | Fits helmets, armor, boots and gloves to each human. Edit `tune.json`, not `fit.json` |
| `integration/fit/carried` | Fits capes, jewelry, weapons, shields and books. Edit `place.py`, `neck.json` or `aims.json` |
| `media` | The paintings of the six humans. Some humans take their colors from them |

The notes also mention checks against earlier versions. Those versions are not in this repository.

## Repeat builds

Blender can store the triangles of some items in a different order on each run. The shapes and colors stay the same.
