//! Key names and characters to X11 keysyms, which is what the portal's
//! `NotifyKeyboardKeysym` takes. Keysyms are layout independent: the
//! compositor finds the key that produces the symbol.
//!
//! Windows and macOS have no keysyms. There the same numbers are turned
//! into [`Named`] keys, so the action protocol reads keys one way on every
//! system.

#[cfg(target_os = "linux")]
pub const BTN_LEFT: i32 = 0x110;
#[cfg(target_os = "linux")]
pub const BTN_RIGHT: i32 = 0x111;
#[cfg(target_os = "linux")]
pub const BTN_MIDDLE: i32 = 0x112;

const RETURN: i32 = 0xff0d;
const TAB: i32 = 0xff09;
const BACKSPACE: i32 = 0xff08;
const ESCAPE: i32 = 0xff1b;

/// The keysym that types `c`.
pub fn keysym_for_char(c: char) -> i32 {
    let u = c as u32;
    match c {
        '\n' | '\r' => RETURN,
        '\t' => TAB,
        '\u{8}' => BACKSPACE,
        '\u{1b}' => ESCAPE,
        // Latin-1 maps one to one.
        _ if (0x20..=0x7e).contains(&u) || (0xa0..=0xff).contains(&u) => u as i32,
        // Everything else is the Unicode keysym range.
        _ => (0x0100_0000 | u) as i32,
    }
}

/// True for keysyms that are held while another key is pressed.
pub fn is_modifier(keysym: i32) -> bool {
    matches!(keysym, 0xffe1..=0xffee)
}

fn keysym_for_name(name: &str) -> Option<i32> {
    let n = name.to_ascii_lowercase();
    let sym = match n.as_str() {
        "ctrl" | "control" => 0xffe3,
        "shift" => 0xffe1,
        "alt" | "option" => 0xffe9,
        "altgr" => 0xfe03,
        "super" | "meta" | "win" | "windows" | "cmd" | "command" => 0xffeb,
        "enter" | "return" => RETURN,
        "tab" => TAB,
        "esc" | "escape" => ESCAPE,
        "backspace" => BACKSPACE,
        "delete" | "del" => 0xffff,
        "insert" | "ins" => 0xff63,
        "home" => 0xff50,
        "end" => 0xff57,
        "pageup" | "pgup" | "page_up" => 0xff55,
        "pagedown" | "pgdn" | "page_down" => 0xff56,
        "left" => 0xff51,
        "up" => 0xff52,
        "right" => 0xff53,
        "down" => 0xff54,
        "space" => 0x20,
        "plus" => 0x2b,
        "minus" => 0x2d,
        "capslock" => 0xffe5,
        "menu" => 0xff67,
        "printscreen" | "print" | "prtsc" => 0xff61,
        _ => {
            if let Some(num) = n.strip_prefix('f').and_then(|d| d.parse::<i32>().ok())
                && (1..=12).contains(&num)
            {
                return Some(0xffbe + num - 1);
            }
            return None;
        }
    };
    Some(sym)
}

/// Parses `ctrl+shift+t`, `enter` or `a` into keysyms in press order.
pub fn parse_combo(combo: &str) -> Result<Vec<i32>, String> {
    let combo = combo.trim();
    if combo.is_empty() {
        return Err("empty key".into());
    }
    // A literal plus key: "+" or "ctrl++".
    let (head, last_is_plus) = if combo == "+" {
        ("", true)
    } else if let Some(head) = combo.strip_suffix("++") {
        (head, true)
    } else {
        (combo, false)
    };

    let mut out = Vec::new();
    for token in head.split('+').map(str::trim).filter(|t| !t.is_empty()) {
        let sym = match keysym_for_name(token) {
            Some(sym) => sym,
            None => {
                let mut chars = token.chars();
                match (chars.next(), chars.next()) {
                    // In a shortcut "ctrl+L" means the l key, not shift+l.
                    (Some(c), None) => keysym_for_char(c.to_lowercase().next().unwrap_or(c)),
                    _ => return Err(format!("unknown key \"{token}\"")),
                }
            }
        };
        out.push(sym);
    }
    if last_is_plus {
        out.push(0x2b);
    }
    if out.is_empty() {
        return Err(format!("unknown key \"{combo}\""));
    }
    Ok(out)
}

/// A key by what it is, for the systems that do not take keysyms.
#[cfg(any(not(target_os = "linux"), test))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Named {
    Control,
    Shift,
    Alt,
    /// The Windows key, or command on a Mac.
    Meta,
    Return,
    Tab,
    Escape,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Left,
    Up,
    Right,
    Down,
    CapsLock,
    Menu,
    PrintScreen,
    /// F1 to F12.
    Function(u8),
    Char(char),
}

/// The key a keysym from [`parse_combo`] or [`keysym_for_char`] stands for.
#[cfg(any(not(target_os = "linux"), test))]
pub fn named(keysym: i32) -> Option<Named> {
    let key = match keysym {
        0xffe3 | 0xffe4 => Named::Control,
        0xffe1 | 0xffe2 => Named::Shift,
        // AltGr is the right-hand alt key.
        0xffe9 | 0xffea | 0xfe03 => Named::Alt,
        0xffe7 | 0xffe8 | 0xffeb | 0xffec => Named::Meta,
        RETURN => Named::Return,
        TAB => Named::Tab,
        ESCAPE => Named::Escape,
        BACKSPACE => Named::Backspace,
        0xffff => Named::Delete,
        0xff63 => Named::Insert,
        0xff50 => Named::Home,
        0xff57 => Named::End,
        0xff55 => Named::PageUp,
        0xff56 => Named::PageDown,
        0xff51 => Named::Left,
        0xff52 => Named::Up,
        0xff53 => Named::Right,
        0xff54 => Named::Down,
        0xffe5 => Named::CapsLock,
        0xff67 => Named::Menu,
        0xff61 => Named::PrintScreen,
        0xffbe..=0xffc9 => Named::Function((keysym - 0xffbe + 1) as u8),
        0x20..=0x7e | 0xa0..=0xff => Named::Char(char::from_u32(keysym as u32)?),
        _ if keysym & 0x7f00_0000 == 0x0100_0000 => {
            Named::Char(char::from_u32(keysym as u32 & 0x00ff_ffff)?)
        }
        _ => return None,
    };
    Some(key)
}

/// Text to type, cut where a key has to be pressed instead.
#[cfg(any(not(target_os = "linux"), test))]
#[derive(Debug, PartialEq)]
pub enum Typed {
    Text(String),
    Key(i32),
}

/// Splits text into runs of characters and the keys between them: a line
/// break is the enter key and a tab the tab key, as it is on Linux.
#[cfg(any(not(target_os = "linux"), test))]
pub fn typed_pieces(text: &str) -> Vec<Typed> {
    let mut pieces = Vec::new();
    let mut run = String::new();
    for c in text.chars() {
        if matches!(c, '\n' | '\r' | '\t' | '\u{8}' | '\u{1b}') {
            if !run.is_empty() {
                pieces.push(Typed::Text(std::mem::take(&mut run)));
            }
            pieces.push(Typed::Key(keysym_for_char(c)));
        } else {
            run.push(c);
        }
    }
    if !run.is_empty() {
        pieces.push(Typed::Text(run));
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_text_is_cut_at_the_keys_in_it() {
        assert_eq!(
            typed_pieces("ls -la\ncd ..\t"),
            [
                Typed::Text("ls -la".into()),
                Typed::Key(0xff0d),
                Typed::Text("cd ..".into()),
                Typed::Key(0xff09),
            ]
        );
        assert_eq!(typed_pieces("héllo"), [Typed::Text("héllo".into())]);
        assert!(typed_pieces("").is_empty());
    }

    #[test]
    fn every_key_the_protocol_names_has_a_name_elsewhere() {
        let names = [
            "ctrl",
            "shift",
            "alt",
            "altgr",
            "super",
            "enter",
            "tab",
            "esc",
            "backspace",
            "delete",
            "insert",
            "home",
            "end",
            "pageup",
            "pagedown",
            "left",
            "up",
            "right",
            "down",
            "space",
            "plus",
            "minus",
            "capslock",
            "menu",
            "printscreen",
            "f1",
            "f12",
        ];
        for name in names {
            let keysym = parse_combo(name).unwrap()[0];
            assert!(named(keysym).is_some(), "{name}");
        }
        assert_eq!(named(parse_combo("cmd").unwrap()[0]), Some(Named::Meta));
        assert_eq!(
            named(parse_combo("f5").unwrap()[0]),
            Some(Named::Function(5))
        );
        assert_eq!(
            named(parse_combo("space").unwrap()[0]),
            Some(Named::Char(' '))
        );
        assert_eq!(named(0x1234_5678), None);
    }

    #[test]
    fn characters_survive_the_trip_through_keysyms() {
        for c in ['a', 'Z', '~', 'é', '€', 'あ', '😀'] {
            assert_eq!(named(keysym_for_char(c)), Some(Named::Char(c)), "{c}");
        }
        assert_eq!(named(keysym_for_char('\n')), Some(Named::Return));
        assert_eq!(named(keysym_for_char('\t')), Some(Named::Tab));
    }

    #[test]
    fn ascii_and_latin1_map_directly() {
        assert_eq!(keysym_for_char('a'), 0x61);
        assert_eq!(keysym_for_char('~'), 0x7e);
        assert_eq!(keysym_for_char('é'), 0xe9);
    }

    #[test]
    fn other_characters_use_the_unicode_range() {
        assert_eq!(keysym_for_char('€'), 0x0100_20ac);
        assert_eq!(keysym_for_char('あ'), 0x0100_3042);
    }

    #[test]
    fn newline_and_tab_become_keys() {
        assert_eq!(keysym_for_char('\n'), 0xff0d);
        assert_eq!(keysym_for_char('\t'), 0xff09);
    }

    #[test]
    fn combos_keep_press_order() {
        assert_eq!(
            parse_combo("ctrl+shift+T").unwrap(),
            vec![0xffe3, 0xffe1, 0x74]
        );
        assert_eq!(parse_combo("Enter").unwrap(), vec![0xff0d]);
        assert_eq!(parse_combo("alt + F4").unwrap(), vec![0xffe9, 0xffc1]);
    }

    #[test]
    fn plus_key_is_reachable() {
        assert_eq!(parse_combo("ctrl++").unwrap(), vec![0xffe3, 0x2b]);
        assert_eq!(parse_combo("+").unwrap(), vec![0x2b]);
        assert_eq!(parse_combo("ctrl+plus").unwrap(), vec![0xffe3, 0x2b]);
    }

    #[test]
    fn unknown_names_are_errors() {
        assert!(parse_combo("ctrl+banana").is_err());
        assert!(parse_combo("").is_err());
    }

    #[test]
    fn modifiers_are_recognised() {
        assert!(is_modifier(0xffe3));
        assert!(is_modifier(0xffeb));
        assert!(!is_modifier(0x61));
    }
}
