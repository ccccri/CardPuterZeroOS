# UI: a hold popup that is its own progress bar

- **Branch:** `feat/hold-popup`
- **Every changed line:** https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/hold-popup
- **Based on:** upstream `dev` at `a633047` (merged in; first written on `dbfb47f`)
- **State:** built and tested in CI. The first version was run on one device
  and its look approved there. The way back down was added after and has not
  been run on a device

![A tap](../img/popup-tap.png)
![Held, leaving an app](../img/popup-exit.png)
![Held on home, power](../img/popup-power.png)

## Why

"Hold to exit" and "Hold for power" were toasts with a 2 px bar along their
foot. The user liked the idea and disliked the bar: a thin line stuck under
the text. The wish: **the shape itself should be the progress**, and the
words should change colour where the fill reaches them, as the new battery's
digits do.

## What it does now

A capsule 36 px high, as wide as its words need, floating above the action
bar over a dimmed screen.

- On its left, a round badge 30 px across, in a colour, with a symbol.
- While the key is held the badge **stretches into the fill**, which crosses
  the capsule in 0.7 s, the same time the hold always took.
- The words are `fg` on the capsule and `bg` where the fill is under them.
  The cut follows the fill's round end, not a straight line.
- The screen behind is darkened (black at 115 of 255).

| Popup | Colour | Symbol |
|---|---|---|
| Leaving an app, "Hold to exit" | `accent` | `x` |
| Esc on home, "Hold for power" | `warning` | `power` |

**Let go early, the fill runs back down** at the pace it came, from where it
got to, and the empty popup stays for the rest of the toast's time: "Hold to
exit" in apps, "Hold Esc for power" on home. A first version jumped to the
empty badge in one frame; the user, trying it on the device, asked for it to
go down as gradually as it went up. This is `widgets::Drain`: it keeps where
the hold got to and when it ended, asks for a frame every 40 ms while it has
somewhere to go, and is dropped at zero, so nothing is left running. Pressing
again starts a new hold from empty. A page with its own Esc menu still opens
the menu at once, as before.

## What did not change

- **Keys held on the action bar** (Delete, and in `feat/store` Hide) keep
  their own bar under the word. The user asked for that.
- The other hints ("Hold to erase", "Hold to restart", "Hold to clear all",
  "Hold to close all") stay plain toasts. They follow a chip or a key that
  shows its own progress.
- The banners at the top ("Hold Esc to close the app", "Hold Tab to lock").
- Hold times, keys, and what each hold does.

## How the look was chosen

Four were drawn: a capsule inside a capsule, a sliding badge, a full screen
sheet, and a wide band over the action keys. The first two were kept and
drawn narrower, because the first widths left empty space beside the words.
**The sliding badge was chosen.** The same four were first tried with an
outline and Terminus text; the user liked neither, so the words use
`body_bold`.

## Code

`crates/gh0st-ui/src/widgets.rs`

```rust
pub fn hold_popup(c, t, bottom, col: Color, symbol: &str, text: &str, pc: u8) -> Rect
```

It takes a colour, not a `Tone`, because leaving fills in `accent` and no
tone names the accent.

Order of drawing: dim the screen, the capsule (`lifted`), the words in `fg`,
the fill (`round_rect`, anti-aliased), then **the words again, one row of the
fill at a time**, each row clipped to the fill's span on that row and drawn
in `bg`. That is how the colour change follows the round end. Then the
badge's symbol.

**It dims what is on the canvas, so it must be called once on a freshly
drawn frame.** Both callers redraw from nothing every frame: the SDK's
`Ui::new` clears the page's area and the bars clear their own, and home
repaints its body and bars. A page that drew only what changed would darken
twice. If you add a caller, check this.

`crates/gh0st-app/src/runtime.rs`: the text of the exit toast is a constant,
`EXIT_HINT`. When the toast that is up has that text, `render` draws
`hold_popup` with the hold's percent, or 0 once the key is up. The toast
itself is unchanged, so every test that reads `toast()` still holds.

`crates/gh0st-shell/src/run.rs`: `power_popup` draws both the held popup and
the "Hold Esc for power" hint (`POWER_HINT`). The toast and its log line are
unchanged, which `power_sim` reads.

`crates/gh0st-ui/examples/design.rs`: the pictures `26-esc-tap` and
`27-esc-hold` use the popup, and `27b-power-hold` is new.

`docs/design.md`: the text under the keys table describes the popup.

## Cost

Each frame of a hold (every 40 ms, for 0.7 s) blends the whole screen once
and draws the words about thirty times, clipped. The first frame writes every
row to the panel, as dimming changes them all. Later frames change only the
popup's rows. **None of this is measured on a device yet.** At rest nothing
runs.

## Tests

CI passed: the existing tests of the toasts and of the power hold run
unchanged. One new test holds `Drain`'s pace. There is **no new test** for
the drawing. The pictures from
`design.rs` were looked at and match the drawing the user chose.

## Not checked

- The way back down on the panel. The fill itself was seen on one device.
- Tearing and smoothness, measured.
- Light palettes, by eye.
- A page that uses `Bars::full()` with a picture on a video plane.

## To take only this

Self contained. It adds one widget and changes two call sites.
