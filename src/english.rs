// SPDX-License-Identifier: GPL-3.0-or-later
//! The menus the studio left behind were never translated: their lines stand in the program itself, in Japanese, while all else comes
//! from text files in each language. Here they are in English, for the developer page only. Each entry: where the program takes
//! the address of a line (`lea`), where that line stands, and ours, to which we turn it. Numbers (%d) are filled in by the title.
#[link(name = "kernel32")]
extern "system" { fn VirtualAlloc(at: u64, size: usize, how: u32, protect: u32) -> *mut u8; }

static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const LINES: [(usize, usize, &str); 75] = [
    // the altar's test menu
    (0x1b6a058, 0x4998778, "Altar"),
    (0x1b6a08c, 0x4998784, "Altar: travel"),
    (0x1b6a0c0, 0x4998790, "Quick altar"),
    (0x1b6a0f4, 0x49987a4, "Quick altar: travel"),
    (0x1b6a12b, 0x49987b8, "Sort what was found"),
    (0x1b76b4f, 0x49987c8, ": a line of help"), // put behind a line's name
    (0x1bb000d, 0x499889e, "News\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\nThe last line"),
    // Debug/Top
    (0x1bbf71c, 0x499931e, "Options"),
    (0x1bbf750, 0x4998c8c, "Gamescom version"),
    (0x1bbf784, 0x4998ca0, "Messengers"),
    (0x1bbf7b8, 0x49b9eec, "Items"),
    (0x1bbf7f3, 0x49a5ed4, "Chalice dungeons"),
    (0x1bbf827, 0x4998cb0, "Weapon blood gems"),
    (0x1bbf85b, 0x4998cbe, "Body gems (runes)"),
    (0x1bbf88f, 0x4998cd0, "Equip magic"),
    (0x1bbf8c3, 0x4998cda, "Level up"),
    (0x1bbf8f7, 0x4998ce8, "Title flow"),
    (0x1bbf92b, 0x4998cf8, "Make a hunter (NewGame)"),
    (0x1bbf958, 0x4998d18, "Timed message"),
    (0x1bbf98c, 0x4998d2c, "Bloodline ranking"),
    (0x1bbf9c0, 0x4998d3c, "League ranking"),
    (0x1bbf9f4, 0x4998d4c, "Kick out"),
    (0x1bbfa28, 0x4998d5a, "Messenger debugging"),
    (0x1bbfa5c, 0x4998d74, "Test: put in souls"),
    (0x1bbfa93, 0x4998d86, "Test: message boxes"),
    (0x1bbfac3, 0x4998da0, "Movies"),
    (0x1bbfaf3, 0x4998daa, "Beta test survey"),
    // Trial_Debug
    (0x1bbffd9, 0x4999032, "Title"),
    (0x1bc0010, 0x499903c, "Character select"),
    // Debug/Gaitem
    (0x1bc01cc, 0x4998dc0, "Storage"),
    (0x1bc01f9, 0x4998dc6, "Buy items"),
    (0x1bc0226, 0x4998dd4, "Insight shop"),
    (0x1bc025a, 0x4998de6, "Sell items"),
    (0x1bc028e, 0x4998df4, "Fortify items"),
    (0x1bc02c2, 0x4998e02, "Repair items"),
    (0x1bc02f6, 0x4998e10, "Crush ritual materials"),
    (0x1bc032a, 0x4998e20, "First right-hand weapon"),
    (0x1bc035e, 0x4998e30, "First left-hand weapon"),
    (0x1bc039c, 0x4998e40, "Break all weapons"),
    (0x1bc03d3, 0x4998e4e, "Fortify all weapons"),
    // TitleFlowDebug
    (0x1bc06dc, 0x4998ef2, "News text (stand-in)\n line 2\n line 3\n line 4\n line 5\n line 6\n line 7\n line 8\n line 9\nline 10\n9 more lines\n8 more lines\n7 more lines\n6 more lines\n5 more lines\n4 more lines\n3 more lines\n2 more lines\n1 more line\nThe end"),
    (0x1bc07b5, 0x4998fc8, "Logos at the start"),
    (0x1bc07e9, 0x4998fd2, "Title screen"),
    (0x1bc081d, 0x4998fe0, "Terms of use"),
    (0x1bc0917, 0x4998fee, "News"),
    (0x1bc0955, 0x4998ffc, "Options (title)"),
    (0x1bc098c, 0x4999014, "Options (NewGame)"),
    // Debug/Messenger
    (0x1bc0bfe, 0x4998e5c, "Read your own notes"),
    (0x1bc0c2b, 0x4998e6e, "Read others' notes"),
    (0x1bc0c58, 0x4998e80, "Read the map's notes"),
    (0x1bc0c85, 0x4998e96, "List of notes written"),
    (0x1bc0cb2, 0x4998ea8, "List of notes read"),
    (0x1bc0cdf, 0x4998eba, "See your own grave"),
    (0x1bc0d0f, 0x4998ec8, "See others' graves"),
    (0x1bc0d3f, 0x4998ed6, "List of your graves"),
    (0x1bc0d6f, 0x4998ee4, "List of others' graves"),
    // what these open
    (0x1bc9d2d, 0x49990e6, "Message, line %d"),
    (0x1bc9fd6, 0x49990e6, "Message, line %d"),
    (0x1bca307, 0x49990fa, "%d souls put in!"),
    (0x1bde664, 0x49991c4, "The debug menu will open"),
    (0x1c09019, 0x49992a4, "All weapons will be broken"),
    (0x1c09279, 0x49992bc, "All weapons will be fortified"),
    (0x1c2da6c, 0x499930c, "Profile %d"),
    (0x1c2de00, 0x499931e, "Options"),
    (0x1c39beb, 0x499958a, "Plus member? (stand-in)"),
    (0x1c4cd36, 0x4999a78, "The menu of fixed altars is no more"),
    (0x1c6987e, 0x4999c02, "Magic"),
    (0x1c94610, 0x4999c54, "You: died, cause unknown"),
    (0x1c94740, 0x4999c6a, "Another: died, cause unknown"),
    (0x1c951e5, 0x4999c80, "Died of cause %d"),
    (0x1c953ad, 0x4999c80, "Died of cause %d"),
    // stand-ins of the whole display, in the studio's menu viewer
    (0x1bfa52b, 0x4999270, "Item 2"),
    (0x1bfa69a, 0x499927c, "Item 3"),
    (0x1bfa801, 0x4999288, "Item 4"),
    (0x1bfa847, 0x4999294, "What someone says"),
];
/// The two graves' screens have one word in their own files: how many flowers were laid down. As long in ours, byte for byte.
const FLOWERS: ([u8; 12], [u8; 12]) = ([0xe7, 0x8c, 0xae, 0xe8, 0x8a, 0xb1, 0xe6, 0x95, 0xb0, 0xef, 0xbc, 0x9a], *b"Flowers:    ");
/// What was just read from a file, before the title sees it.
pub fn file(name: &str, read: &mut [u8]) {
    if !ON.load(std::sync::atomic::Ordering::Relaxed) || !name.contains("/menu/tombmessage") { return; }
    flowers(read);
}
fn flowers(read: &mut [u8]) { while let Some(k) = read.windows(12).position(|w| w == FLOWERS.0) { read[k..k + 12].copy_from_slice(&FLOWERS.1); } }
/// Two lines of Debug/Top, the rankings, wait for ever for a server and cannot be left. They are not put in: instead of calling what
/// adds a line (and gives back the menu it was given) the program goes on with the menu.
const RANKINGS: [usize; 2] = [0x1bbf998, 0x1bbf9cc];
const ADDS: usize = 0x1b76c30;
fn leave_out(code: &mut [u8], at: usize) -> bool {
    let Some(c) = code.get_mut(at..at + 5) else { return false };
    if c[0] != 0xe8 || (at + 5) as i64 + i32::from_le_bytes([c[1], c[2], c[3], c[4]]) as i64 != ADDS as i64 { return false; }
    c.copy_from_slice(&[0x48, 0x89, 0xf8, 0x90, 0x90]); // mov rax, rdi
    true
}
/// Turns one `lea` from one text to another, when it is the one we know.
fn turn(code: &mut [u8], at: usize, from: usize, to: i64) -> bool {
    let Some(c) = code.get_mut(at..at + 7) else { return false };
    let far = i32::from_le_bytes([c[3], c[4], c[5], c[6]]) as i64;
    if !matches!(c[0], 0x48 | 0x4c) || c[1] != 0x8d || c[2] & 0xc7 != 5 || (at + 7) as i64 + far != from as i64 { return false; }
    let Ok(far) = i32::try_from(to - (at + 7) as i64) else { return false };
    c[3..7].copy_from_slice(&far.to_le_bytes());
    true
}
/// All of them. The texts must lie close by, as such an instruction reaches only 2 GB.
pub fn begin(program: &mut [u8]) {
    let base = program.as_ptr() as u64;
    let words: Vec<Vec<u16>> = LINES.iter().map(|l| l.2.encode_utf16().chain([0]).collect()).collect();
    let size = 2 * words.iter().map(Vec::len).sum::<usize>();
    let near = (base + program.len() as u64 + 0xffff) & !0xffff;
    let room = (0..0x4000).map(|k| unsafe { VirtualAlloc(near + (k << 16), size, 0x3000, 4) }).find(|p| !p.is_null());
    let Some(room) = room else { println!("NOTE  no room for the studio's menus in English"); return };
    let (mut at, mut done) = (room as u64, 0);
    for (l, w) in LINES.iter().zip(&words) {
        unsafe { std::ptr::copy_nonoverlapping(w.as_ptr(), at as *mut u16, w.len()) };
        done += turn(program, l.0, l.1, at as i64 - base as i64) as usize;
        at += 2 * w.len() as u64;
    }
    ON.store(true, std::sync::atomic::Ordering::Relaxed);
    for at in RANKINGS { if !leave_out(program, at) { println!("NOTE  a ranking stays in the studio's menu"); } }
    println!("DEV   {done} of {} lines of the studio's menus are in English", LINES.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_known_line_is_turned() {
        let mut c = [0x90, 0x48, 0x8d, 0x35, 0x10, 0, 0, 0, 0x90];
        assert!(!turn(&mut c, 1, 0x19, 0x100) && !turn(&mut c, 0, 0x18, 0x100) && !turn(&mut c, 5, 0x18, 0x100));
        assert!(!turn(&mut c, 1, 0x18, 1 << 40), "too far away");
        assert!(turn(&mut c, 1, 0x18, 0x100));
        assert_eq!(c, [0x90, 0x48, 0x8d, 0x35, 0xf8, 0, 0, 0, 0x90]);
    }
    #[test]
    fn a_word_in_a_file_and_a_line_left_out() {
        let mut f = "<b>\u{732e}\u{82b1}\u{6570}\u{ff1a}</b>".as_bytes().to_vec();
        flowers(&mut f);
        assert_eq!(f, b"<b>Flowers:    </b>");
        let mut c = vec![0u8; 16];
        c[4] = 0xe8; c[5..9].copy_from_slice(&(ADDS as i32 - 9).to_le_bytes());
        assert!(!leave_out(&mut c, 3) && leave_out(&mut c, 4) && !leave_out(&mut c, 4));
        assert_eq!(c[4..9], [0x48, 0x89, 0xf8, 0x90, 0x90]);
    }
    #[test]
    fn lines_are_plain_and_only_once() {
        let mut at: Vec<_> = LINES.iter().map(|l| l.0).collect();
        at.sort(); at.dedup();
        assert_eq!(at.len(), LINES.len());
        assert!(LINES.iter().all(|l| !l.2.is_empty() && l.2.is_ascii() && l.2.split('\n').all(|s| s.len() < 40)));
    }
}
