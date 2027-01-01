#!/bin/sh
# Writes assets/land/rebuilt.txt again after somebody has changed ground or buildings. It looks at the
# ground of c907b67 and at that of today, and takes some minutes. `JOBS=2` for fewer cores.
set -eu
cd "$(dirname "$0")/.."
game=$PWD
old=$(mktemp -d)
trap 'rm -rf "$old"' EXIT
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$game/target}" OLD_GROUND="$old/ground.bin"
git -C "$(git rev-parse --show-toplevel)" archive c907b67 game gate mind | tar -x -C "$old"
sed -i 's/^pub(super) fn \(reached\|storey_at\)/pub fn \1/' "$old/game/src/sim/foot.rs"
cp tools/old_ground.rs "$old/game/tests/"
(cd "$old/game" && cargo test --release --locked -j "${JOBS:-$(nproc)}" --test old_ground)
touch src/lib.rs
cargo test --release --locked -j "${JOBS:-$(nproc)}" --features=minds --lib -- --ignored write_the_map_of_new_ground
git diff --stat -- assets/land/rebuilt.txt
