//! Reading `assets/balance.txt` again while the game runs.
use bellward_effects::{
    Range,
    sim::{Balance, Numbers},
};
use bevy::log::{info, warn};
use std::path::{Path, PathBuf};

fn path() -> PathBuf {
    std::env::var_os("BELLWARD_BALANCE").map_or_else(
        || concat!(env!("CARGO_MANIFEST_DIR"), "/assets/balance.txt").into(),
        PathBuf::from,
    )
}
fn read(path: &Path) -> Result<Numbers, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Balance::read(&text).map(Numbers::from)
}
/// The file as it is now, before any server starts. Without a right one the game plays by the
/// numbers it was built with.
pub fn first() {
    match read(&path()) {
        Ok(n) => n.play_by(),
        Err(e) => warn!("The balance the game was built with counts. {e}"),
    }
}
/// The file as it is now, from the next tick on. A wrong one changes nothing.
/// Returns what to tell the player.
pub fn again(g: &mut Range) -> String {
    from(g, &path())
}
fn from(g: &mut Range, path: &Path) -> String {
    match read(path) {
        Ok(n) => {
            n.play_by();
            g.server.rebalance(n);
            info!("Read {}", path.display());
            "New balance".into()
        }
        Err(e) => {
            warn!("The balance stays as it was. {e}");
            let mut lines = e.lines();
            let first = lines.next().unwrap_or_default();
            match lines.count() {
                0 => format!("The balance stays: {first}"),
                n => format!("The balance stays: {first}, and {n} more"),
            }
        }
    }
}

#[test]
fn a_wrong_file_changes_nothing_and_names_its_line() {
    let right = include_str!("../../tests/data/balance.txt");
    let fixed = Numbers::from(Balance::read(right).unwrap());
    fixed.play_by();
    let mut g = Range::default();
    let path = std::env::temp_dir().join(format!("balance-{}.txt", std::process::id()));
    // No other test looks at the fuel.
    let line = right
        .lines()
        .position(|l| l.contains("1 Log heats"))
        .unwrap();
    let with = |fuel: &str| {
        let mut lines: Vec<_> = right.lines().map(str::to_owned).collect();
        lines[line] = format!("pieces that 1 Log heats | {fuel}");
        std::fs::write(&path, lines.join("\n")).unwrap();
    };
    let fuel = |g: &Range| (g.server.snapshot().balance().fuel, Numbers::default().fuel);
    let before = fuel(&g);
    with("many");
    let said = from(&mut g, &path);
    assert!(said.contains(&format!("line {}: ", line + 1)), "{said}");
    assert_eq!(fuel(&g), before);
    with("7");
    assert_eq!(from(&mut g, &path), "New balance");
    assert_eq!(fuel(&g), (7., 7.));
    std::fs::remove_file(&path).unwrap();
    assert!(from(&mut g, &path).contains("The balance stays"));
    assert_eq!(fuel(&g), (7., 7.));
    fixed.play_by();
}
