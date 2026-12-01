# UI: the battery with the percent inside, a filled Wi-Fi fan

- **Branch:** `feat/status-bar`
- **Every changed line:** https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/status-bar
- **Based on:** upstream `dev` at `a633047` (merged in; first written on `dbfb47f`)
- **Touches:** `crates/gh0st-ui` and `docs/design.md`. Nothing else
- **State:** built and tested in CI. Run on one device, 0.5.2 with the three
  topics: the user judged the battery and the Wi-Fi very good

![The bar](../img/bar-normal.png)
![Home with the new bar](../img/home-new-bar.png)

## Why

The user of this fork looked at the bar on the panel and said two things.

1. **The battery was wide.** A 17x10 outline, a nub, a gap and "87%" in
   Terminus took about twice the room one icon needs. On a 320 px bar that
   room is the title's.
2. **The Wi-Fi mark read as mobile signal.** Four rising bars is what a phone
   uses for the cellular network. The CardputerZero has no modem.

## What it looks like now

**Battery.** A pill, 23x11, with rounded ends and a 2x5 nub. It is filled
from the left up to the percent. The percent is drawn inside it, with no `%`
sign. Where the fill has passed under a digit, that part of the digit is the
ground colour (`bg`); elsewhere it is `fg`. So one digit can be half and
half.

| State | Fill |
|---|---|
| Normal | `fg` |
| 20% and under | `warning` |
| 5% and under | `critical` |
| Charging | `accent`, with the bolt after the nub |

The unfilled part is `mix(bg, muted, 110)`.

![Charging](../img/bar-charging.png)
![The fill cutting a digit at 62%](../img/bar-62.png)

**Wi-Fi.** A filled fan, 13x9, in four steps. Level `n` of 4 lights the
bottom `n` bands. The unlit bands take the same colour as the empty battery.
At level 0 the whole fan is unlit.

## How it was chosen, round by round

Pictures were judged full screen on the real panel at 320x170, because a
scaled picture on a computer hides what matters there.

1. A 23x12 pill with 4x7 one pixel digits, and two Wi-Fi fans: thin arcs and
   a filled wedge. **The arcs were hard to see** on the panel. The wedge was
   clear. The wedge was chosen.
2. The digits were "not quite clear", most where the fill's edge cut them.
   They became 5x9 with two pixel stems, in a 25x13 pill. Much more
   readable.
3. The 25x13 pill looked **heavy**. It became 23x11 with 5x7 digits that keep
   the two pixel stems. Approved.

Other battery styles were drawn and turned down: a fill whose edge snaps
between digits (the idea in Momentum's `BarPercent` for the Flipper Zero), a
solid pill whose colour tells the state, an outline with a number, and five
blocks. Only ideas were looked at. No code or art was copied from any other
firmware.

## Code

`crates/gh0st-ui/src/widgets.rs`

- `BATTERY_W`, `BATTERY_H`, `BATTERY_ROUND`: the pill. `BATTERY_ROUND` holds
  how many pixels each of the outer rows loses, which makes the round ends.
- `DIGIT_W`, `DIGIT_H`, `DIGITS`: ten 5x7 digits as bytes, `#` for ink. They
  are not a font: no baked face has bold figures this small that fit three
  to the pill.
- `WIFI_W`, `WIFI_FAN`, `wifi_fan`: the fan. Each pixel in the art is a digit,
  the level that lights it.
- `battery()`: rewritten. It draws the pill a row at a time, split at the
  fill's edge, then the digits pixel by pixel in one of two colours, then the
  bolt when charging. It still returns its left edge, so the rest of the bar
  lays out as before.
- `BOLT_H` has its own value now. It was derived from the old height.
- `draw_status()`: `Net::Wifi` calls `wifi_fan` where it called
  `signal_bars`. **`signal_bars` stays**: Settings' Wi-Fi list uses it.
- `Percent`, the helper that formats "87%", stays: other widgets use it.

Nothing allocates. The bar redraws once a minute, as before.

`crates/gh0st-ui/examples/mockups.rs` (new). It draws the top bar in each
case, at panel size and 3x, into `mockups/statusbar`, so a change to the bar
can be judged picture by picture. It finds earned palettes too (`EARNED`),
so Phantom is one of the cases.

`docs/design.md`: "Right: the device" describes the new battery and fan.

## Tests

- The old test `charging_draws_a_bolt_inside_the_battery_and_moves_nothing`
  described the bolt inside the outline, so it **was replaced**, not edited:
  `charging_adds_a_bolt_and_leaves_the_clock_alone`. With the bolt after the
  pill, what is left of it moves while charging. The test holds the part that
  matters: nothing from the clock rightwards changes.
- A compile time check holds that "100" and its gaps fit in the pill.
- CI (format, clippy, every test, the static device build, the compat job)
  passed on the branch. See the log in [CHANGES.md](../CHANGES.md) for run
  links.

## Not checked

- On the device it was judged by eye, in the user's own settings only.
- Not measured: memory and speed. The change draws a few hundred single
  pixel fills more per bar redraw.
- Looked at in two palettes (Mint, Paper) and Phantom. The other palettes are
  covered by the design lint in the tests, not by eye.

## To take only this

The branch touches no file another of our branches needs. `feat/store` also
edits `widgets.rs`, in different places; git merges the two without help.

## The network list takes the fan too

2026-12-01. The list in Settings still drew four bars (`Row::signal`). It
draws the same fan now, so the two agree. `signal_bars` is removed from
`widgets.rs` (a removal, so no `[fork]` mark stands where it was). The fan is
2 px wider than the bars, and the width a row's label leaves for it grew to
match. In the top bar, what is left of the fan sits 2 px further left.

![Networks, with the fan](../img/pr-wifi/networks-after.png)

Checked on simulator renders only, not on a device.

## Offered upstream in two parts

`pr/wifi` is the fan alone, on upstream `dev` at `03422bd`, without `[fork]`
marks, with upstream's design pictures redrawn. **Opened on 2026-12-01 as
[therezor/CardPuterZeroOS#27](https://github.com/therezor/CardPuterZeroOS/pull/27).** The same day a second commit,
`5605fdb`, was pushed to it: an audit against upstream's rules found that
colour amounts belong in `theme.rs`. The unlit tint's `110` is now
`theme::UNLIT`, used by `wifi_fan` in `widgets.rs`. The 14 design pictures and
the program sizes are the same as before. The battery will be a pull
request of its own. `pr/status-bar`, both together, is not going to be sent.

