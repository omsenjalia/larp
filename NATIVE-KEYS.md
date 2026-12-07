# Vertex's native keys for larp (`native-keys.txt`)

Ported from **Vertex 2.0.1** (`Vertex-2.0-Tester-Pack`, build `7a4af29`): its
true native keyboard & mouse controls — the `native-keys.txt` RAGE action
dispatch, one console button per key per place — moved into larp's mouse and
keyboard code.

## What was ported

- **The map itself**: the pack ships Vertex's full `data\native-keys.txt`
  (layout v2, 74 lines), every key of it active: WASD, Space, Shift, Ctrl, N,
  RightAlt, Left/Right Click, the wheel, Tab, F, E, Q, R, H, C, M, T, I/J/K/L,
  Esc, P, Enter, the arrows and Numpad 4/5/6/8.
- **One button per key per place**, as the file's notes describe: a key
  presses one pad button in a vehicle, one on foot, one in the game's menus
  (pause, map, phone, shop). The seat decides in play (larp's own seat
  reading); the menus decide on their own.
- **Menus on the keyboard**: WASD is the left stick (it moves the map and
  steps the lists), Enter is A, Esc is B, P pauses, the arrows are the D-pad,
  Numpad 4/5/6/8 is the right stick (the map turns with it).
- **The mouse in play**: left click = RT on foot and RB in a vehicle (drive-by
  and aircraft fire), right click = LT on foot and LB in a vehicle. The wheel
  pages the weapon wheel's slots (RT and LT pulses). On the menus and map the
  mouse stays the cursor's own (`MenuMouse`), as before.
- **Walk** (Vertex's `VERTEX_WALK_TOGGLE` / `VERTEX_WALK_HOLD`): **N** toggles
  walking, **RightAlt** walks while held — the left stick capped at 45 %, on
  foot.
- **Live re-read**: the file is checked once a second; a change applies while
  playing, no restart. A key added while playing works at once (a key that
  `bindings.ini` also binds needs a restart to leave that binding).

## What it replaces

- The **victory-scarlett-3070 keybind table** in `bindings.ini` stays for the
  settings (`Sensitivity`, `NativeAim`, `AimSensitivity`, `InvertY`,
  `MenuMouse`, `Sprint`, `SprintMode`) and for the keys Vertex leaves
  unbound (`Z` aims, `X`, `V` and `Backspace`). Every key Vertex binds is
  taken out of `bindings.ini`'s hands — the two cannot both press a button
  (as `C`: RT there, look behind (R3) in Vertex).
- `C` is **look behind** now (R3), not an alternate trigger; `E` in a vehicle
  is the horn (L3), not D-pad Right; `Q` in a vehicle is the radio (D-pad
  Left, hold); `H` is the vehicle's D-pad Right (headlights, roof, weapons,
  VTOL); `T` is the character switcher (D-pad Right held); the middle mouse
  button is unbound (as in Vertex's file).
- In the driver's seat the mouse buttons no longer swap to the triggers
  (accelerate/brake); they are RB and LB, as Vertex binds them. `W` and `S`
  still drive (RT and LT).

## Files in the port

| File | What |
|---|---|
| `src/crates/larp-hle/src/modules/gameinput/nativekeys.rs` | **new**: the layout v2 reader (key names, the per-place pad map), the walk keys, the once-a-second re-read (with 5 tests) |
| `src/crates/larp-hle/src/modules/gameinput/mnk.rs` | native keys applied over the bindings' pad each poll; the keys the file binds are filtered out of `bindings.ini`'s map |
| `bin/launch.ps1` | `native_keys` in `options.ini` handed on as `LARP_NATIVE_KEYS` (default: `data\native-keys.txt`; `0` off) |
| `options.ini` | the `native_keys` switch and its note |
| `data/native-keys.txt` | Vertex's file, already in the pack; edit it to rebind a key line |

## Switches

| Switch | Default | Meaning |
|---|---|---|
| `native_keys` (options.ini) / `LARP_NATIVE_KEYS` | `1` | `1` the pack's file, a path another file, `0` off |
| `LARP_MNK_BINDINGS` | `bindings.ini` | unchanged; keeps the settings and the keys Vertex leaves unbound |

Not ported (they live in Vertex's launcher, not in the key file): the F1
re-binding UI, the live prompt-glyph lock (`LARP_PROMPTS` here is the
equivalent), and `VERTEX_KEYS_FILE`/`VERTEX_NATIVE_INPUT` environment switches
— `LARP_NATIVE_KEYS` is theirs.

Checked: `cargo test -p larp-hle --lib nativekeys` 5/5, including every key
of the shipped file mapped; `cargo build --release -p larp` clean. Not
checked: an in-game run (needs the game).
