# Boot: an animation in the accent that opens onto the first screen

- **Branch:** `feat/boot-splash`
- **Every changed line:** [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/boot-splash)
- **Based on:** upstream `dev` at `a633047`
- **State:** built, and upstream's checks pass in CI. The two programs were
  joined under `--sim` on a device's own CPU, without root. **Never seen on a
  panel. Never run as a boot unit.**

## Why

At boot the user saw M5Stack's logo on white flash by. It looked like a
fault. They asked for an animation seen as early as possible, for at least a
minimum time, lasting as long as the boot does, with a pleasant way into the
lock screen. How the boot goes today is measured in
[the design note](../notes/boot-splash.md).

## What it does

| | |
|---|---|
| ![the loop](../img/boot-loop.png) | The loop: one diamond lit, the three behind fading, one step each 450 ms, in the user's accent |
| ![lit](../img/boot-out-180.png) | Ready: the four light together (first 180 ms) |
| ![opening](../img/boot-out-400.png) | They fly apart and a diamond window opens |
| ![open](../img/boot-out-520.png) | The real lock screen, nearly whole. 720 ms in all |

These are the shell's mockups, drawn by the code that runs.

## How it was chosen

The user picked the diamonds over a logo with a bar, asked twice for them
slower and for them to follow the theme's accent, and picked this way out (B)
from three drawn ones.

## How it works, and the code

The page for it is written as upstream's own docs are:
`docs/boot-splash.md` on the branch. It has the handover, the failures, the
panel and what runs as root.

| File | Change |
|---|---|
| `crates/gh0st-ui/src/splash.rs` | new: the loop's frame and the way out, with three tests |
| `crates/gh0st-ui/src/fb.rs` | `Framebuffer::activate`: a forced `FBIOPUT_VSCREENINFO` |
| `crates/gh0st-shell/src/splash.rs` | new: the program (`serve`, the panel, the accent) and the shell's end (`hand_over`, `play_out`), with six tests |
| `crates/gh0st-shell/src/run.rs` | `leave_splash`, called before the first flush |
| `crates/gh0st/src/main.rs` | the `splash` role |
| `crates/gh0st/tests/splash_sim.rs` | new: both real programs, joined by a socket, under `--sim` |
| `crates/gh0st-shell/examples/mockups.rs` | four pictures |
| `packaging/systemd/splash/` | new: the unit, and the drop-in that stands `fb_load` aside |
| `os/packages/gh0st/stage.sh`, the preset, `units-system.expected` | the image gets both |

`scripts/deploy.sh` is **not** changed.

## Cost

One frame in 450 ms while the device boots, and nothing after: the program
exits. The way out is full frames for 720 ms. Not measured on a device: the
program's memory, its CPU, and what it adds to the boot.

The 1.8 s minimum makes a boot longer whenever the panel comes up less than
1.8 s before the shell is ready. On the measured boot the gap was about 2.2 s.

## Tests

- Unit tests: the lit diamond goes round; the way out starts as the loop and
  ends as the next screen; the handover waits its minimum; with no panel the
  shell is not held; with no shell the program stops; the accent is read
  from a plain file only
- One end to end test of the real binary in both roles
- On one device, as a normal user: the unit file passes
  `systemd-analyze verify`; the build for the device does the handover under
  `--sim`; with the old binary installed the drop-in lets the logo show
- `apply-patches.sh` puts all four topics on upstream `dev`

## Not checked

In order of risk.

1. **Does the panel light?** Nothing before this program sets the mode.
   `activate` is there for that, and only a real boot can show it works.
2. The unit's sandbox lines at that point of the boot.
3. The first frame's timing: whether it comes before or after udev, and
   whether `/proc/fb` names the panel by then.
4. First-boot setup (the animation is meant to stay away) and the image
   build with the new unit.
5. Shutdown and restart: nothing new draws there. The white logo is only at
   boot.

## To take only this

The branch stands alone on `dev`. It touches no other topic's lines, but
`run.rs` is also changed by the hold popup: the four apply in the order in
`topics.list`.
