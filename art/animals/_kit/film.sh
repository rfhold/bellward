#!/usr/bin/env bash
# All clips of an animal as a film from the game's angle: film.sh ID.glb SCRATCH OUT.mp4 [PX_PER_METRE] [PICTURE_CENTER_HEIGHT]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); glb=$1 tmp=$2 out=$3 px=${4:-190} high=${5:-1}
font=${FONT:-/usr/share/fonts/noto/NotoSans-Bold.ttf}; mkdir -p "$tmp"; : > "$tmp/list.txt"
for clip in ${CLIPS:-Standing Eating Walking Running Leaping Striking Casting Hurt Falling Rising}; do
  if [ ! -s "$tmp/$clip.mp4" ]; then
    rm -rf "${tmp:?}/$clip"
    blender -b -t 2 --factory-startup --python-exit-code 1 -P "$here/stage.py" -- "$glb" "$tmp/$clip" --all --clips "$clip" --px "$px" --high "$high" --size 1280 720 --samples "${SAMPLES:-3}" > "$tmp/$clip.log" 2>&1
    ffmpeg -y -loglevel error -framerate 30 -i "$tmp/$clip/%05d.png" -vf "drawtext=fontfile=$font:text=$clip:x=48:y=h-88:fontsize=38:fontcolor=0xE8DFC8:shadowcolor=black@.7:shadowx=2:shadowy=2" -c:v libx264 -crf 19 -preset medium -threads 3 -pix_fmt yuv420p "$tmp/$clip.part.mp4"
    mv "$tmp/$clip.part.mp4" "$tmp/$clip.mp4"; rm -rf "${tmp:?}/$clip"
  fi
  echo "file '$clip.mp4'" >> "$tmp/list.txt"
done
[ -n "${CLIPS:-}" ] || ffmpeg -y -loglevel error -f concat -safe 0 -i "$tmp/list.txt" -c copy -movflags +faststart "$out"
