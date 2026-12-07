# Mouse and keyboard for larp (CNF), ported from Darner

> **Vertex's native keys** (`native-keys.txt`, one button per key per place, walk on N and
> RightAlt, live re-read) are now the pack's key map — see **[NATIVE-KEYS.md](NATIVE-KEYS.md)**.
> This file describes the mouse-and-keyboard system they drive.

Native **1:1 mouse aiming** and **keyboard key prompts** for larp, off by default (`LARP_MNK=1`
turns them on; the pack's `options.ini` does it with `mouse_keyboard = 1`, which `bin\launch.ps1`
hands on as `LARP_MNK`). The code is Darner's (TrustNo1, GPL-3.0), moved into larp and wired to its
input, window and start-up code; the key list is the victory-scarlett-3070 one (`keybinds.txt`).

## What it adds

Everything is **off by default**. It only switches on with `LARP_MNK=1` (or `options.ini`'s
`mouse_keyboard = 1`), so nothing changes for anyone who doesn't ask for it.

- **1:1 mouse aiming.** The mouse turns the game's own camera directly, the way Darner does:
  - It hooks `look_pull` at `0x140e4e3d0` (build 1.0.2.1) and adds the raw mouse motion to the
    heading and pitch deltas.
  - The motion is scaled by the sensitivity and by the game's own zoom scale, so aiming down
    sights slows it in proportion.
  - Input is Windows raw input: no pointer speed, no acceleration, no smoothing, no stick dead
    zone.
- **Mouse capture.** The cursor is hidden and kept inside the window during play. It is let go
  in these cases:
  - the pause menu, map, shop menu or a modal screen;
  - the game's front-end, or before the world loads;
  - the F10 menu is open;
  - the window loses focus;
  - the player presses **F6** (F6 again, or a click in the window, takes it back).
- **Mouse buttons** (the seat decides, read from the game's entity state):

  | Seat | Left | Right | Middle |
  |---|---|---|---|
  | On foot, passenger, flying | RT (fire) | LT (aim) | R3 |
  | Driving | RT (accelerate) | LT (brake, reverse) | R3 |

  As in `keybinds.txt`: the handbrake (RB) and cover (LB) are the keys `Q` and `Tab`.

- **Keys** (the victory-scarlett-3070 keybinds, `keybinds.txt`):
  - WASD move (in the driver's seat W and S are throttle and brake), I/J/K/L look, Z/C triggers,
    Space/Enter, R/Backspace, X, F, Tab, Q, Shift, Ctrl, Esc, V/M and the arrows. Letters are read
    by their position on the keyboard, so AZERTY works.
  - Plus a `bindings.ini` in Darner's format (`LARP_MNK_BINDINGS`; the pack sets it to
    `bindings.ini` beside `options.ini`, and the file's list is built in when unset). A key the file
    binds drives only its binding.
  - `LARP_BINDINGS_ONLY=1` uses the file's keys alone.
  - The keyboard keeps pressing the pad even when a controller is in use.
- **Weapon wheel.** While the wheel is open, the mouse pushes the right stick toward the
  direction it moves.
- **Sensitivity.** Press `[` and `]` to change it in 15% steps while playing (logged, not
  saved).
- **Keyboard key prompts.** With mouse and keyboard on, the game's Xbox button pictures are
  redrawn as the keys bound to each control (from `bindings.ini`, e.g. `Space`, `F`, `LMB`).
  - Started with a controller only (`LARP_MNK` unset), the Xbox pictures stay.
  - Chosen once at the start; a key rebound while playing shows after the next start.
  - Letters follow the keyboard layout (Z for forward on AZERTY).
  - The look directions show no key (the mouse is the right stick), and the game's animated
    prompts keep their own pictures.

### Switches

| Switch | Default | Meaning |
|---|---|---|
| `LARP_MNK` | off | `1` turns mouse and keyboard on (the pack's `options.ini`: `mouse_keyboard = 1`) |
| `LARP_NATIVE_MOUSE` | on (with `LARP_MNK=1`) | `0` = keys only, no mouse camera |
| `LARP_MOUSE_SENS` | `0.0015` | radians per mouse count (0.00005 to 0.05) |
| `LARP_MOUSE_INVERT_Y` | off | `1` inverts up and down |
| `LARP_MNK_BINDINGS` | the built-in list (`bindings.ini`'s) | path of a Darner-format `bindings.ini` |
| `LARP_BINDINGS_ONLY` | off | `1` = only the file's keys |
| `LARP_WHEEL_SENS` | `0.008` | stick push per mouse count on the weapon wheel |
| `LARP_PROMPTS` | `auto` | `auto`: keys when `LARP_MNK=1`, else Xbox; `keys` or `xbox` force one |

## Files in the patch

| File | What |
|---|---|
| `crates/larp-loader/src/callhook.rs` | **new**: Darner's register-preserving entry hook and return stub, unchanged apart from a header note (`hook_entry`, `after_stub`, with its tests) |
| `crates/larp-hle/src/mousehook.rs` | **new**: the look hook, the pause/menu checks, the weapon-wheel check, and the vehicle seat |
| `crates/larp-hle/src/modules/gameinput/mnk.rs` | **new**: switches, `bindings.ini`, stand-in pad, raw input, capture and seat-based mouse buttons (with 3 tests) |
| `crates/larp-hle/src/modules/gameinput.rs` | with `LARP_MNK=1`, the stand-in pad comes from `mnk::pad` (always, controller or not) |
| `crates/larp-hle/src/modules/lifecycle.rs` | registers raw mouse input on the title's window; handles `WM_INPUT`, `WM_SETCURSOR`, mouse buttons, focus loss, move/size (cursor clip), F6, `[` and `]` |
| `crates/larp-hle/src/settings/menu.rs`, `settings.rs` | `is_open()`, so the mouse is let go while the F10 menu is up |
| `apps/larp/src/run.rs` | `larp_hle::mousehook::install(image.base())` after the other hooks, before the title runs |
| `crates/larp-hle/Cargo.toml` | windows-sys features `Win32_UI_Input` and `Win32_Graphics_Gdi`; `larp-core` |
| `crates/larp-game/src/prompts.rs`, `prompts/{hook,font,playstation}.rs` | **new**: Darner's prompt redraw (the icon movie redrawn as key caps), unchanged from gamingwithhomie/larp |
| `crates/larp-formats/src/gfx.rs`, `crates/larp-core/src/pad.rs` | **new**: the UI movie reader/writer and the pad-control table the prompts need (same source) |
| `crates/larp-loader/src/windows.rs`, `lib.rs` | `code_address`, `read_pointer`, `write_pointer`, `SlotError` for the prompt hook (same source) |
| `crates/larp-game/src/lib.rs`, `Cargo.toml` | build 1.0.2.1 listed in `KNOWN_BUILDS` with the prompt hook's offsets (`0x62f3388`, `0xebba60`, as in Darner) |
| `apps/larp/src/run.rs` | `key_prompts`: picks keys or Xbox (`LARP_PROMPTS`), hands over the bound keys and the keyboard's letters, places the hook |
| `Cargo.lock` | the new links between our own crates only (no new outside crates) |

Every address is checked first:
- The hook and every read of game data wait until the 8 bytes at `0x140e4e3d0` match build
  1.0.2.1.
- With any other build, the log says so, and you get keys only, with no mouse camera.

## How to build

This repository is the original larp source (`1c2a608`, first commit) plus the mouse and keyboard commits.
Build it as usual (Rust 1.98.1, Visual Studio 2022 C++ tools, the Windows SDK's dxc):

```
cargo build --release --locked -p larp
```

No new outside crates are needed. Start `larp.exe` the usual way (for example `bin\launch.ps1`,
which reads `options.ini` and sets the switches), with this set first when it is started by hand:

```
$env:LARP_MNK = '1'
# optional: $env:LARP_MNK_BINDINGS = '<path to a Darner bindings.ini>'
```

The same change as one patch for other trees: `git diff 05f798a HEAD -- crates apps Cargo.lock`.

## Tested so far

- `cargo build --release --locked -p larp`: no errors, no warnings.
- Tests:
  - `cargo test -p larp-game prompts`: 60 passed.
  - `cargo test -p larp-hle mnk`: 3 passed.
  - `cargo test -p larp-loader callhook`: 3 passed (the hook mechanism, on real code pages).
- A real start with game build 1.0.2.1 logged:
  - `native mouse camera hook installed … at=0x140e4e3d0`
  - `key bindings … buttons=18`
  - `raw mouse input on the title's window`
- Played about 7 minutes in the open world with mouse aiming and driving (mouse captured and let
  go correctly on the pause menu and modal screens; seat changes logged).
- **Key prompts not yet verified in play** (build and tests only).

## Left out (not ported from Darner)

- The world map's mouse cursor and drag.
- Mouse hover and clicks in the game's own menus (keys work there: Enter, Esc, the arrows).
- Mouse-wheel bindings.
- Darner's bypass of the vehicle camera's auto-centring (the game's own behaviour stays).
- Darner's F1 settings rows.

## Credit and licence

The mouse and keyboard code is Darner's, by TrustNo1 (git.gtahub.st/trustno1/Darner,
release v2026.12.04.01, GPL-3.0). The prompt redraw is also Darner's, taken from
gamingwithhomie/larp (commit `d5656ef`, GPL-3.0), which ported it to larp first; here it is
wired to the mouse-and-keyboard bindings and switched on automatically. Darner traces back to
VIctory, as larp does. Both projects
are GPL-3.0, so this port stays GPL-3.0, and the new files name where they come from. It was
adapted to larp's input poll, window procedure and hook start-up.
