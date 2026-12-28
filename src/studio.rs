// SPDX-License-Identifier: GPL-3.0-or-later
//! Our developer menu, made of what the makers left behind: other starts than the title, their test switches (`dev`), and all places
//! with a lantern. The launcher shows it before the game, F4 over the running game. What is started from the launcher this way plays
//! with a copy of the saves in `dev-saves`, so that jumping about does no harm; only there F4 lists the places too.
use crate::dev;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Does { Nothing, Start(&'static str), Switch(usize), View, Menus, Menu(&'static str), Numbers, Place(u32), Back }
pub struct Line { pub name: &'static str, pub note: &'static str, pub does: Does }
const fn head(name: &'static str, note: &'static str) -> Line { Line { name, note, does: Does::Nothing } }
const fn start(name: &'static str, note: &'static str, of: &'static str) -> Line { Line { name, note, does: Does::Start(of) } }
const fn switch(name: &'static str, note: &'static str, k: usize) -> Line { Line { name, note, does: Does::Switch(k) } }
const fn place(name: &'static str, id: u32) -> Line { Line { name, note: "", does: Does::Place(id) } }

/// The numbers and what stands there are from the map files: each lantern has its number and, mostly, a note of whoever placed it.
const LINES: [Line; 117] = [
    head("Start with", "The lines of the makers' own start menu that still open something."),
    start("The title, as ever", "The game with the switches and places below at hand.", "title"),
    Line { name: "Map viewer", note: "Loads your hunter, then flies. Left and right: every place, up and down: every area.", does: Does::View },
    start("Model viewer", "Looks at characters and things one by one.", "model"),
    Line { name: "Menu viewer", note: "Loads your hunter, then opens any menu of the game, also those the studio left.", does: Does::Menus },
    start("Menu viewer, the studio's", "The old one. Its second line shows the whole display with stand-in names; the first is empty, its file was left out.", "menu"),
    start("Movement test", "Counts each creature's movements and what they take.", "module"),
    start("Gamescom show", "The start for the fair in Cologne, 2014.", "gamescom"),
    start("Tokyo Game Show", "The start for the fair in Tokyo, 2014.", "tgs"),
    start("Network test", "The start of the test version for players, autumn 2014.", "beta"),
    head("Switches", "The makers' own, for the running game."),
    switch("Free camera", "F5. Flies, then stands still while you play on, then is off.", 0),
    switch("You cannot die", "F6. Hits still hurt, the last one never comes.", 1),
    switch("Enemies stand still", "F7. They neither walk nor strike.", 2),
    switch("Nothing runs out", "F8. Stamina, bullets and the like.", 3),
    Line { name: "Numbers on screen", note: "F2. How many pictures a second, then everything about them.", does: Does::Numbers },
    head("Menus", "The game's own, and what the studio left. Circle closes one and brings this list back."),
    Line { name: "The pause menu", note: "", does: Does::Menu("") },
    Line { name: "What you carry", note: "", does: Does::Menu("Inventory") },
    Line { name: "What you wear", note: "", does: Does::Menu("Equipment") },
    Line { name: "Quick items", note: "", does: Does::Menu("Shortcut") },
    Line { name: "Quick items, the second", note: "", does: Does::Menu("SecondaryShortcut") },
    Line { name: "The hunter's numbers", note: "", does: Does::Menu("Status") },
    Line { name: "Level up", note: "", does: Does::Menu("LevelUp") },
    Line { name: "Storage", note: "", does: Does::Menu("Depository") },
    Line { name: "Shop: buy", note: "", does: Does::Menu("Item/Buy") },
    Line { name: "Shop: sell", note: "", does: Does::Menu("Item/Sell") },
    Line { name: "Workshop: repair", note: "", does: Does::Menu("Item/Repair") },
    Line { name: "Workshop: fortify", note: "", does: Does::Menu("Item/Reinforce") },
    Line { name: "Workshop: take apart", note: "", does: Does::Menu("Item/Crash") },
    Line { name: "The first weapon", note: "", does: Does::Menu("Item/FirstRightWeapon") },
    Line { name: "Blood gems", note: "", does: Does::Menu("GemEquip/Weapon") },
    Line { name: "Runes", note: "", does: Does::Menu("GemEquip/Body") },
    Line { name: "Messengers", note: "", does: Does::Menu("Messenger") },
    Line { name: "Write a note", note: "", does: Does::Menu("BloodMessage/Edit") },
    Line { name: "Make a hunter", note: "", does: Does::Menu("CharaMake") },
    Line { name: "System", note: "", does: Does::Menu("System") },
    Line { name: "Controls", note: "", does: Does::Menu("System/Control") },
    Line { name: "Camera and sound", note: "", does: Does::Menu("System/Environment") },
    Line { name: "Brightness", note: "", does: Does::Menu("System/Brightness") },
    Line { name: "Network", note: "", does: Does::Menu("System/Network") },
    Line { name: "Language", note: "", does: Does::Menu("System/Language") },
    Line { name: "Leave the game", note: "", does: Does::Menu("System/ExitGame") },
    Line { name: "Chalice altar", note: "", does: Does::Menu("Channel/Top") },
    Line { name: "Chalice: make a dungeon", note: "", does: Does::Menu("Channel/Generate") },
    Line { name: "Chalice: search by word", note: "", does: Does::Menu("Channel/KeywordSearch") },
    Line { name: "Chalice: search by kind", note: "", does: Does::Menu("Channel/ConditionalSearch") },
    Line { name: "Chalice: share", note: "", does: Does::Menu("Channel/ShareSetting") },
    Line { name: "Quick match", note: "", does: Does::Menu("QuickMatch/Top") },
    Line { name: "The studio's debug menu", note: "", does: Does::Menu("Debug/Top") },
    Line { name: "The studio's item maker", note: "", does: Does::Menu("Debug/Gaitem") },
    Line { name: "The studio's messenger test", note: "", does: Does::Menu("Debug/Messenger") },
    Line { name: "Fair version: test menu", note: "", does: Does::Menu("Trial_Debug") },
    Line { name: "Fair version: title", note: "", does: Does::Menu("Trial_Title") },
    Line { name: "Fair version: choose a hunter", note: "", does: Does::Menu("Trial_CharacterSelect") },
    Line { name: "New game options", note: "", does: Does::Menu("NewGameOption") },
    Line { name: "Order of the title", note: "", does: Does::Menu("TitleFlowDebug") },
    head("Hunter's Dream", ""),
    place("Where you come in", 2100999),
    place("The old workshop", 2110950),
    head("Central Yharnam", ""),
    place("Iosefka's clinic", 2410950),
    place("Top of the ladder", 2410951),
    place("Great Bridge, the vicar", 2410952),
    place("Tomb of Oedon, Father Gascoigne", 2410953),
    head("Cathedral Ward", ""),
    place("The chapel", 2400950),
    place("Grand Cathedral, the boss's room", 2400951),
    head("Upper Cathedral Ward", ""),
    place("First seat", 2420950),
    place("Second seat", 2420952),
    place("Third seat", 2420951),
    head("Old Yharnam", ""),
    place("First lantern", 2300950),
    place("Second lantern", 2300951),
    place("Third lantern", 2300952),
    head("Hemwick Charnel Lane", ""),
    place("First lantern", 2200950),
    place("Second lantern", 2200951),
    head("Forbidden Woods", ""),
    place("First lantern", 2700950),
    place("Second lantern", 2700951),
    head("Castle Cainhurst", ""),
    place("Where the coach stops", 2500950),
    place("The queen's hall", 2500951),
    place("The boss's room", 2500952),
    head("Yahar'gul, Unseen Village", ""),
    place("Start", 2800950),
    place("The boss's room", 2800951),
    place("The first time", 2800952),
    place("Fourth lantern", 2800953),
    head("Lecture Building", ""),
    place("Start", 3200950),
    place("Nightmare school, first floor", 3200951),
    place("The idiot spider", 3200952),
    place("Nightmare school, second floor", 3200953),
    head("Nightmare Frontier", ""),
    place("First lantern", 3300950),
    place("Second lantern", 3300951),
    head("Nightmare of Mensis", "The makers called it the trap road."),
    place("Before the bridge", 2600950),
    place("The boss's room, the lord of the nightmare", 2600952),
    place("Before the first lift", 2600953),
    place("The boss's room, death and darkness", 2600951),
    head("Hunter's Nightmare", ""),
    place("Start", 3400950),
    place("Half way", 3400951),
    place("The boss's room, Ludwig", 3400952),
    place("The boss's room, the vicar", 3400953),
    head("Research Hall", ""),
    place("The entrance", 3500950),
    place("The first boss's room", 3500951),
    place("The boss's room", 3500952),
    head("Fishing Hamlet", ""),
    place("The entrance", 3600950),
    place("Half way", 3600951),
    place("The boss's room", 3600952),
];
const HERE: [Line; 1] = [Line { name: "Back", note: "", does: Does::Back }];

/// Whether this game was started from the developer page, or for a test: then the saves are a copy.
pub fn copied() -> bool { ["BB_STUDIO", "BB_VIEW", "BB_OPEN"].iter().any(|v| std::env::var_os(v).is_some()) }
/// The lines as they count here: starts only before the game, switches only in it, places in the game only with copied saves.
pub fn lines(inside: bool) -> Vec<&'static Line> {
    let mut out: Vec<&'static Line> = vec![];
    let mut part = 0; // 0 starts, 1 switches, 2 places, 3 menus
    if inside && dev::menus() { return LINES.iter().filter(|l| l.name == "Menus" || matches!(l.does, Does::Menu(_))).chain(&HERE).collect(); }
    for l in &LINES {
        match l.does { Does::Start(_) | Does::View | Does::Menus => part = 0, Does::Menu(_) => part = 3, Does::Switch(_) => part = 1, Does::Place(_) => part = 2, Does::Nothing => { part = match l.name { "Start with" => 0, "Switches" => 1, "Menus" => 3, _ => 2 } } _ => {} }
        if match part { 0 => !inside, 1 => inside, 3 => inside && copied(), _ => !inside || copied() } { out.push(l); }
    }
    out.extend(&HERE);
    out
}
/// All places in their order, for the map viewer: the area and which one it is, the name, the lantern's number.
pub fn places() -> Vec<(usize, &'static str, &'static str, u32)> {
    let mut area = (0, "");
    LINES.iter().filter_map(|l| match l.does { Does::Nothing => { area = (area.0 + 1, l.name); None } Does::Place(p) => Some((area.0, area.1, l.name, p)), _ => None }).collect()
}
/// The next line that does something.
pub fn next(l: &[&Line], at: usize, by: i32) -> usize {
    let mut k = at as i32;
    loop { k += by; if k < 0 || k >= l.len() as i32 { return at; } if l[k as usize].does != Does::Nothing { return k as usize; } }
}
/// The first line of the part after this one, or of the part before.
pub fn part(l: &[&Line], at: usize, by: i32) -> usize {
    let heads: Vec<usize> = (0..l.len()).filter(|k| l[*k].does == Does::Nothing).collect();
    let now = heads.iter().rposition(|h| *h < at).unwrap_or(0) as i32;
    heads.get((now + by).clamp(0, heads.len() as i32 - 1) as usize).map_or(at, |h| h + 1)
}
/// What stands at the right of a line: how a switch is.
pub fn state(d: Does) -> &'static str { match d { Does::Switch(k) => dev::state(k), Does::Numbers => ["Off", "Speed", "Everything"][crate::looks::looks().numbers.min(2) as usize], _ => "" } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_lines_lead_somewhere() {
        let l = lines(false);
        assert!(l.iter().all(|x| !matches!(x.does, Does::Switch(_))) && l[0].name == "Start with" && next(&l, 0, 1) == 1 && next(&l, 1, -1) == 1);
        assert_eq!(l[part(&l, 1, 1)].name, "Where you come in");
        assert_eq!(l[part(&l, part(&l, 1, 1), -1)].name, "The title, as ever");
        assert_eq!(l[next(&l, l.len() - 1, 1)].does, Does::Back);
        for x in &LINES { match x.does { Does::Start(s) => assert!(dev::BOOTS.iter().any(|b| b.0 == s), "{s}"), Does::Place(p) => assert!((2_100_000..3_700_000).contains(&p)), _ => {} } }
        let p = places();
        assert_eq!((p.len(), p[0].1, p[0].3, p[2].1), (45, "Hunter's Dream", 2100999, "Central Yharnam"));
        let here = lines(true);
        assert!(here.iter().all(|x| !matches!(x.does, Does::Start(_))) && here[1].does == Does::Switch(0));
    }
}
