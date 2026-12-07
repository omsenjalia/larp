//! Vertex's native keys (`native-keys.txt`, layout v2) pressing the
//! stand-in pad. `LARP_NATIVE_KEYS=<file>` (the pack's `options.ini` sets it
//! to `data\native-keys.txt`): each line binds keys the Vertex way,
//!
//! ```text
//! Key = play actions | menu actions
//! ```
//!
//! one console button per key per place: in play the key's actions split by
//! seat (in a vehicle, on foot), in the game's menus (pause, map, phone,
//! shop) the menu side. The map of what each key presses comes from the
//! file's own notes (Space = A, Left Click = RT on foot and RB in a vehicle,
//! A in menus, and so on); a key the file binds is taken from
//! `bindings.ini`, which keeps the settings and the keys Vertex leaves
//! unbound (`Z`, `V`, `Alt`, `Backspace`, `X`). The file is re-read while
//! playing within a second of a change. `N` toggles walk, `RightAlt` walks
//! while held: the left stick capped, on foot.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use super::{A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER, RIGHT_STICK, UP, VIEW, X, Y};

/// The mouse buttons and the wheel as pseudo virtual keys, as `mnk` counts
/// them.
pub(super) const LEFT_CLICK: u8 = 1;
pub(super) const RIGHT_CLICK: u8 = 2;
pub(super) const WHEEL_UP: u8 = 0x0E;
pub(super) const WHEEL_DOWN: u8 = 0x0F;

/// One pad element a key presses.
#[derive(Clone, Copy, Debug, PartialEq)]
enum PadOut {
    /// A button's bit.
    Btn(u32),
    /// A trigger, all the way down.
    TriggerL,
    TriggerR,
    /// A stick's direction, all the way over: the left or right stick's
    /// X or Y, `1` up or right, `-1` down or left.
    LeftX(i8),
    LeftY(i8),
    RightX(i8),
    RightY(i8),
}

/// What one key presses, per place.
#[derive(Clone, Copy, Debug, Default)]
struct KeyDef {
    /// In a vehicle (driving, at the controls of an aircraft, any seat).
    vehicle: &'static [PadOut],
    /// On foot.
    foot: &'static [PadOut],
    /// In the game's menus (pause, map, phone, shop).
    menu: &'static [PadOut],
}

/// The keys Vertex binds and what each presses, from the file's own notes.
/// A key the file binds that is not here is ignored (logged).
fn def(name: &str) -> Option<KeyDef> {
    use PadOut::*;
    let d = |vehicle: &'static [PadOut], foot: &'static [PadOut], menu: &'static [PadOut]| KeyDef { vehicle, foot, menu };
    Some(match name.to_ascii_uppercase().as_str() {
        // Movement: throttle and brake in vehicles (the stick steers), the
        // stick on foot; in menus the left stick (the map, the lists).
        "W" => d(&[TriggerR], &[LeftY(1)], &[LeftY(1)]),
        "S" => d(&[TriggerL], &[LeftY(-1)], &[LeftY(-1)]),
        "A" => d(&[LeftX(-1)], &[LeftX(-1)], &[LeftX(-1)]),
        "D" => d(&[LeftX(1)], &[LeftX(1)], &[LeftX(1)]),
        // A: jump, handbrake. Nothing in menus (Enter confirms there).
        "SPACE" => d(&[Btn(A)], &[Btn(A)], &[]),
        // Sprint on foot is the sprint machinery's (Shift, SprintMode);
        // in menus Shift is the stick clicked (L3).
        "SHIFT" => d(&[], &[], &[Btn(LEFT_STICK)]),
        // B on foot: crouch and the B prompts. Nothing in vehicles or menus.
        "CTRL" => d(&[], &[Btn(B)], &[]),
        // Walk: N toggles it, RightAlt walks while held (custom, below).
        "N" | "RIGHTALT" => d(&[], &[], &[]),
        // Mouse: RT (fire) on foot, RB in vehicles, A in menus; LT (aim) on
        // foot, LB in vehicles, B in menus.
        "LEFTCLICK" => d(&[Btn(RIGHT_SHOULDER)], &[TriggerR], &[Btn(A)]),
        "RIGHTCLICK" => d(&[Btn(LEFT_SHOULDER)], &[TriggerL], &[Btn(B)]),
        // The wheel pages the weapon wheel's slots (RT and LT) in play; on
        // the menus and map the mouse's own wheel handles it (menumouse).
        "WHEELUP" => d(&[TriggerR], &[TriggerR], &[]),
        "WHEELDOWN" => d(&[TriggerL], &[TriggerL], &[]),
        // LB on foot: hold for the weapon wheel. Nothing in vehicles.
        "TAB" => d(&[], &[Btn(LEFT_SHOULDER)], &[]),
        // Y everywhere: enter / exit vehicle, Y prompts, the menu's Y option.
        "F" => d(&[Btn(Y)], &[Btn(Y)], &[Btn(Y)]),
        // D-pad Right on foot (interact, talk), the horn (L3) in vehicles,
        // the next tab (RB) in menus.
        "E" => d(&[Btn(LEFT_STICK)], &[Btn(RIGHT)], &[Btn(RIGHT_SHOULDER)]),
        // RB on foot (cover, the emote wheel), the radio (D-pad Left) in
        // vehicles, the previous tab (LB) in menus.
        "Q" => d(&[Btn(LEFT)], &[Btn(RIGHT_SHOULDER)], &[Btn(LEFT_SHOULDER)]),
        // X on foot and in menus: reload, melee, the menu's X option; in
        // vehicles the vehicle melee.
        "R" => d(&[Btn(X)], &[Btn(X)], &[Btn(X)]),
        // D-pad Right in vehicles: headlights, roof, next vehicle weapon,
        // VTOL mode.
        "H" => d(&[Btn(RIGHT)], &[], &[]),
        // Right stick click: look behind, R3 in menus.
        "C" => d(&[Btn(RIGHT_STICK)], &[Btn(RIGHT_STICK)], &[Btn(RIGHT_STICK)]),
        // View: the map in play, Select in menus.
        "M" => d(&[Btn(VIEW)], &[Btn(VIEW)], &[Btn(VIEW)]),
        // D-pad Right held: the character switcher.
        "T" => d(&[], &[Btn(RIGHT)], &[]),
        // The right stick while a radial menu (character switcher, wheels)
        // is open.
        "I" => d(&[RightY(1)], &[RightY(1)], &[]),
        "K" => d(&[RightY(-1)], &[RightY(-1)], &[]),
        "J" => d(&[RightX(-1)], &[RightX(-1)], &[]),
        "L" => d(&[RightX(1)], &[RightX(1)], &[]),
        // Menu (pause) in play, Back (B) in menus.
        "ESC" => d(&[Btn(MENU)], &[Btn(MENU)], &[Btn(B)]),
        // The Menu button everywhere (the second pause key).
        "P" => d(&[Btn(MENU)], &[Btn(MENU)], &[Btn(MENU)]),
        // Enter confirms in menus; in play it only skips cutscenes (B).
        "ENTER" => d(&[Btn(B)], &[Btn(B)], &[Btn(A)]),
        // The D-pad: phone (Up), HUD (Down), the player menu (Left), shop
        // sell / document page (Right); in menus the same, and the lists.
        "ARROWUP" | "UP" => d(&[Btn(UP)], &[Btn(UP)], &[Btn(UP)]),
        "ARROWDOWN" | "DOWN" => d(&[Btn(DOWN)], &[Btn(DOWN)], &[Btn(DOWN)]),
        "ARROWLEFT" | "LEFT" => d(&[Btn(LEFT)], &[Btn(LEFT)], &[Btn(LEFT)]),
        "ARROWRIGHT" | "RIGHT" => d(&[Btn(RIGHT)], &[Btn(RIGHT)], &[Btn(RIGHT)]),
        // Numpad: X and B in vehicles (4 = X, 6 = B), the aircraft's pitch
        // and the motorbike's lean (8 = stick forward, 5 = stick back); the
        // right stick in menus.
        "NUMPAD4" => d(&[Btn(X)], &[], &[RightX(-1)]),
        "NUMPAD6" => d(&[Btn(B)], &[], &[RightX(1)]),
        "NUMPAD8" => d(&[LeftY(1)], &[], &[RightY(1)]),
        "NUMPAD5" => d(&[LeftY(-1)], &[], &[RightY(-1)]),
        _ => return None,
    })
}

/// A key's name in the file as a virtual key.
fn key(name: &str) -> Option<u8> {
    let name = name.trim();
    if name.len() == 1 {
        let c = name.as_bytes()[0];
        if c.is_ascii_alphanumeric() {
            return Some(c.to_ascii_uppercase());
        }
    }
    Some(match name.to_ascii_uppercase().as_str() {
        "LEFTCLICK" | "MOUSE1" => LEFT_CLICK,
        "RIGHTCLICK" | "MOUSE2" => RIGHT_CLICK,
        "MIDDLECLICK" | "MOUSE3" => 4,
        "MOUSE4" => 5,
        "MOUSE5" => 6,
        "WHEELUP" => WHEEL_UP,
        "WHEELDOWN" => WHEEL_DOWN,
        "BACKSPACE" => 8,
        "TAB" => 9,
        "ENTER" => 13,
        "SHIFT" => 16,
        "CTRL" => 17,
        "ALT" => 18,
        "ESC" => 27,
        "SPACE" => 32,
        "RIGHTALT" => 0xA5,
        "LEFTALT" => 0xA4,
        "ARROWUP" | "UP" => 0x26,
        "ARROWDOWN" | "DOWN" => 0x28,
        "ARROWLEFT" | "LEFT" => 0x25,
        "ARROWRIGHT" | "RIGHT" => 0x27,
        "NUMPAD4" => 0x64,
        "NUMPAD5" => 0x65,
        "NUMPAD6" => 0x66,
        "NUMPAD8" => 0x68,
        _ => {
            let hex = name.strip_prefix("0x").or_else(|| name.strip_prefix("0X"))?;
            u8::from_str_radix(hex, 16).ok().filter(|v| *v > 0 && *v < 255)?
        }
    })
}

/// The parsed file: a key's virtual key to what it presses.
struct Loaded {
    keys: HashMap<u8, KeyDef>,
    /// When the file changed last, for the live re-read.
    modified: Option<SystemTime>,
}

/// Parses the layout: `Key = play actions | menu actions`, `#` comments.
/// What the actions say is not needed beyond the key (the notes above hold
/// what each key presses), but a line that binds nothing known is kept out.
fn parse(file: &str, modified: Option<SystemTime>) -> Loaded {
    let mut keys = HashMap::new();
    for line in file.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let Some((name, rest)) = line.split_once('=') else { continue };
        for name in name.split(',') {
            let Some(vk) = key(name) else { continue };
            let Some(def) = def(name) else {
                tracing::warn!(key = name.trim(), "native keys: key bound in the file but not mapped; ignored");
                continue;
            };
            keys.insert(vk, def);
        }
        let _ = rest;
    }
    Loaded { keys, modified }
}

/// The loaded file, re-read within a second of a change. `None`: off
/// (`LARP_NATIVE_KEYS` unset) or the file never read.
fn loaded() -> Option<&'static Loaded> {
    static LOADED: OnceLock<Mutex<Option<&'static Loaded>>> = OnceLock::new();
    let slot = LOADED.get_or_init(|| Mutex::new(load().map(boxed)));
    let mut slot = slot.lock().unwrap_or_else(|e| e.into_inner());
    // The re-read: once a second, only while the file is there. The old
    // version stays in memory (a file the player edits is a rare thing).
    if let Some(current) = slot.as_mut() {
        static LAST_CHECK: OnceLock<Mutex<Instant>> = OnceLock::new();
        let last = LAST_CHECK.get_or_init(|| Mutex::new(Instant::now() - Duration::from_secs(2)));
        let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
        if last.elapsed() >= Duration::from_secs(1) {
            *last = Instant::now();
            if let Ok(state) = std::fs::metadata(&path()).and_then(|m| m.modified()) {
                if Some(state) != current.modified {
                    if let Some(re) = load() {
                        tracing::info!(keys = re.keys.len(), "native keys: the file changed, re-read");
                        *current = boxed(re);
                    }
                }
            }
        }
    }
    *slot
}

/// Leaks a parsed file so its reference can live for the process.
fn boxed(loaded: Loaded) -> &'static Loaded {
    Box::leak(Box::new(loaded))
}

/// The file's path (`LARP_NATIVE_KEYS`).
fn path() -> std::path::PathBuf {
    std::env::var_os("LARP_NATIVE_KEYS")
        .map(Into::into)
        .unwrap_or_else(|| std::path::PathBuf::from("data\\native-keys.txt"))
}

/// Reads and parses the file; `None` unset. A file that does not read keeps
/// the keys off (a warn once).
fn load() -> Option<Loaded> {
    let file = std::env::var_os("LARP_NATIVE_KEYS")?;
    match std::fs::read_to_string(&file) {
        Ok(text) => {
            let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
            let loaded = parse(&text, modified);
            tracing::info!(
                file = %std::path::Path::new(&file).display(),
                keys = loaded.keys.len(),
                "native keys: on, the file's keys press the pad"
            );
            Some(loaded)
        }
        Err(e) => {
            tracing::warn!("native keys: off, the file does not read: {e}");
            None
        }
    }
}

/// Whether native keys are on (the file read).
pub(crate) fn enabled() -> bool {
    loaded().is_some()
}

/// The keys the file binds: `bindings.ini` keeps its hands off these.
pub(super) fn claimed() -> &'static HashSet<u8> {
    static CLAIMED: OnceLock<HashSet<u8>> = OnceLock::new();
    CLAIMED.get_or_init(|| loaded().map(|l| l.keys.keys().copied().collect()).unwrap_or_default())
}

/// Walk: `N` toggles it, `RightAlt` walks while held. The left stick is
/// capped on foot while walking.
const WALK_SCALE: f32 = 0.45;
static WALK_TOGGLED: AtomicBool = AtomicBool::new(false);
static WALK_HELD: AtomicBool = AtomicBool::new(false);

pub(crate) fn walking() -> bool {
    WALK_TOGGLED.load(Relaxed) || WALK_HELD.load(Relaxed)
}

/// A native key's press into the pad: `down` whether the key is held now,
/// `menu` whether the game's menus have the input, `vehicle` whether the
/// seat is one (any seat: driving, an aircraft, a passenger's).
pub(super) fn apply(pad: &mut PadState, vk: u8, down: bool, menu: bool, vehicle: bool) {
    let Some(loaded) = loaded() else { return };
    // The walk keys first: they shape the stick, they press no button.
    match vk {
        0x4E /* N */ if down && !WALK_EDGE.swap(true, Relaxed) => {
            let on = !WALK_TOGGLED.load(Relaxed);
            WALK_TOGGLED.store(on, Relaxed);
            tracing::info!(walk = on, "native keys: walk toggled");
            return;
        }
        0x4E => {
            if !down {
                WALK_EDGE.store(false, Relaxed);
            }
            return;
        }
        0xA5 /* RightAlt */ => {
            WALK_HELD.store(down, Relaxed);
            return;
        }
        _ => {}
    }
    let Some(def) = loaded.keys.get(&vk) else { return };
    if !down {
        return;
    }
    let outs = if menu { def.menu } else if vehicle { def.vehicle } else { def.foot };
    for out in outs {
        match *out {
            PadOut::Btn(bit) => pad.buttons |= bit,
            PadOut::TriggerL => pad.left_trigger = pad.left_trigger.max(1.0),
            PadOut::TriggerR => pad.right_trigger = pad.right_trigger.max(1.0),
            PadOut::LeftX(v) => pad.left_x = push(pad.left_x, v),
            PadOut::LeftY(v) => pad.left_y = push(pad.left_y, v),
            PadOut::RightX(v) => pad.right_x = push(pad.right_x, v),
            PadOut::RightY(v) => pad.right_y = push(pad.right_y, v),
        }
    }
}

/// A stick's push: full over in the direction, keeping any push the other
/// way (a key and the bindings' stick do not fight to nought).
fn push(now: f32, v: i8) -> f32 {
    let v = f32::from(v);
    if (now < 0.0) == (v < 0.0) || now == 0.0 {
        v
    } else {
        now
    }
}

/// Caps the left stick while walking: `N` toggled it or `RightAlt` is held,
/// on foot only (in a vehicle the stick steers, in the menus it moves the
/// map).
pub(super) fn cap_walk(pad: &mut PadState, menu: bool, vehicle: bool) {
    if menu || vehicle || !walking() {
        return;
    }
    let length = pad.left_x.hypot(pad.left_y);
    if length > WALK_SCALE {
        let scale = WALK_SCALE / length;
        pad.left_x *= scale;
        pad.left_y *= scale;
    }
}

/// `N`'s press edge, so a held key toggles once.
static WALK_EDGE: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_names() {
        assert_eq!(key("W"), Some(b'W'));
        assert_eq!(key("w"), Some(b'W'));
        assert_eq!(key("Space"), Some(32));
        assert_eq!(key("LeftClick"), Some(LEFT_CLICK));
        assert_eq!(key("RightClick"), Some(RIGHT_CLICK));
        assert_eq!(key("WheelUp"), Some(WHEEL_UP));
        assert_eq!(key("ArrowUp"), Some(0x26));
        assert_eq!(key("Numpad8"), Some(0x68));
        assert_eq!(key("RightAlt"), Some(0xA5));
        assert_eq!(key("0xA2"), Some(0xA2));
        assert_eq!(key("NotAKey"), None);
    }

    #[test]
    fn every_key_in_the_file_is_mapped() {
        // The file that ships: every key it binds must press something.
        let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../data/native-keys.txt"));
        let Ok(file) = file else { return }; // the pack's file may not be beside a test run
        let loaded = parse(&file, None);
        assert!(!loaded.keys.is_empty(), "the file bound nothing");
        for line in file.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() || !line.contains('=') {
                continue;
            }
            let name = line.split('=').next().unwrap().trim();
            let vk = key(name).expect(name);
            assert!(loaded.keys.contains_key(&vk), "{name} did not parse into the map");
        }
    }

    #[test]
    fn mouse_sides() {
        let click = def("LeftClick").unwrap();
        assert_eq!(click.foot, &[PadOut::TriggerR]);
        assert_eq!(click.vehicle, &[PadOut::Btn(RIGHT_SHOULDER)]);
        assert_eq!(click.menu, &[PadOut::Btn(A)]);
        let aim = def("RightClick").unwrap();
        assert_eq!(aim.foot, &[PadOut::TriggerL]);
        assert_eq!(aim.vehicle, &[PadOut::Btn(LEFT_SHOULDER)]);
        assert_eq!(aim.menu, &[PadOut::Btn(B)]);
    }

    #[test]
    fn menu_and_play_sides() {
        let esc = def("Esc").unwrap();
        assert_eq!(esc.foot, &[PadOut::Btn(MENU)]);
        assert_eq!(esc.menu, &[PadOut::Btn(B)]);
        let w = def("W").unwrap();
        assert_eq!(w.vehicle, &[PadOut::TriggerR]);
        assert_eq!(w.foot, &[PadOut::LeftY(1)]);
        assert_eq!(w.menu, &[PadOut::LeftY(1)]);
    }

    #[test]
    fn a_stick_keeps_the_other_way() {
        assert_eq!(push(0.0, -1), -1.0);
        assert_eq!(push(0.5, 1), 1.0);
        // The bindings hold the stick left; a native key pushing right does
        // not zero it.
        assert_eq!(push(-1.0, 1), -1.0);
    }
}
