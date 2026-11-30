# Boot: M5Stack with Gh0st OS, from the firmware to the lock screen

- **Branch:** `feat/boot-splash`
- **Every changed line:** [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/boot-splash)
- **Based on:** upstream `dev` at `a633047`
- **State:** built, upstream's checks pass in CI. The firmware's file is the
  same bytes as Raspberry Pi's own assembler makes. **Booted on one device:
  the whole sequence shows, from the firmware to the lock screen.** The one
  glitch at the handover, and the dark panel, are fixed (build `fddd949`)

## Why

The user filmed a boot: about 13 seconds of a blank blue panel after power
on, then a few seconds of our loading animation. The blank was the problem.
It does not say whether the device is starting. The animation, which Linux
can only show once it has the panel, came too late to help, and the user
called it useless. M5's own image shows a picture from the first moment,
because its firmware draws it. Raspberry Pi's firmware can now do that for
anyone.

## What it does

| | |
|---|---|
| ![still](../img/boot-still.png) | **Firmware**, before Linux: the still picture |
| ![line](../img/boot-line.png) | **Linux** has the panel: the same picture, and a line runs under it, so the boot is seen to go on |
| ![mark](../img/boot-out-200.png) | **Shell ready:** the words leave and the mark comes to the middle, taking the accent |
| ![filled](../img/boot-out-440.png) | Its four diamonds fill |
| ![open](../img/boot-out-640.png) | They fly apart, and a window opens onto the real lock screen. 860 ms in all |

These are the shell's mockups, drawn by the code that runs.

## How it was chosen

1. Diamonds or a logo with a bar: the diamonds, slower, in the accent.
2. Three ways out: B, the diamonds opening.
3. After filming it: a picture from the firmware in place of the loading
   animation, as a collaboration of the two names. Four layouts and a short
   firmware intro were drawn. **The user chose the two names side by side.**
   An intro was left out: the firmware's waits hold up the boot.

## How it works, and the code

`docs/boot-splash.md` on the branch is the page for it, written as upstream's
docs are.

| File | Change |
|---|---|
| `assets/boot/words.png` | new: the two names and the rule, exported from the approved design. Inter |
| `crates/gh0st-ui/src/splash.rs` | new: the still picture, the line, the way out. Three tests |
| `crates/gh0st-ui/src/splash_file.rs` | new: the firmware's file. Two tests, one reads the file back into the picture |
| `crates/gh0st-ui/src/theme.rs` | the boot screen's two colours |
| `crates/gh0st-ui/src/fb.rs` | `Framebuffer::activate` |
| `crates/gh0st-shell/src/splash.rs` | new: Linux's program, `--firmware`, and the shell's end. Seven tests |
| `crates/gh0st-shell/src/run.rs` | `leave_splash`, before the first flush |
| `crates/gh0st/src/main.rs` | the `splash` role |
| `crates/gh0st/tests/splash_sim.rs` | new: both real programs under `--sim` |
| `crates/gh0st-shell/examples/mockups.rs` | five pictures |
| `packaging/systemd/splash/`, `stage.sh`, the preset, `units-system.expected` | the unit, `fb_load` standing aside, the image |

**Not in the branch yet:** the image doesn't write the firmware's file or its
`config.txt` line. [splash-test.sh](../tools/splash-test.sh) does both on a
device. For the image, the file would be made at build time and the line
added to its `config.txt`. That waits for the first real boot.
`scripts/deploy.sh` is not changed.

## Made fast on purpose

- **No minimum time.** The earlier form held the shell until 1.8 s of
  animation had shown. Now the program answers at once.
- **The way out is 860 ms.** The approved drawing ran 1.15 s; it was
  tightened to three quarters.
- **The firmware's waits are 90 ms** where M5's file has 120: the picture's
  own 35 ms on the wire covers the rest of the panel's 120.
- **While Linux boots, two rows of 96 pixels** change every 40 ms.
- **No black frame of ours at the handover:** the first frame is in the
  framebuffer before the mode is set.
- The fork's programs are **74 KB (0.4%) larger** than the same build of
  upstream `dev`, all topics together.

## Checked

- Unit and end to end tests in CI
- `fork-build` compares our file with `splash_assembler.py` at a pinned
  commit: the same 109,537 bytes
- On the device, without root: the file's 15 panel commands are **the same,
  in order,** as its `/lib/firmware/cardputerzero,st7789v_lcd.bin`; writing
  the file takes 9 ms; the handover works under `--sim` on its CPU
- The edit of `config.txt` and its removal, on copies: the file came back
  byte for byte, and the first copy is kept beside it
- `apply-patches.sh` puts all four topics on upstream `dev`

## The first boot with the firmware's picture

2026-11-30, build `00c8251`.

- **The stock firmware on the CM0 showed the picture.**
- When Linux took over, the glass went dark and stayed dark. The shell, the
  boot screen's program and every service ran as they should. A key lit the
  backlight on a black glass.
- The driver's `te_stats`: `period_ns 0`, `blind 90`. The panel never pulsed.
- `echo 1 > /sys/class/graphics/fb0/device/reset`, 100 s later, brought it
  back: the pulse timed at 19.5 ms, and the user saw the picture.
- The kernel log has one `Timeout waiting for TE signal` at 6.64 s, 0.1 s
  after the panel's driver came up. **Healthy boots have it too**: in a mode
  set, the pipe's update runs before its enable, so the first send goes to a
  panel not yet set up.
- **Tried on the mended panel, same boot:** three resets, and three disable
  and enable cycles of the framebuffer. The panel pulsed after each. So a set
  up of a lit panel is not enough to darken it. What is left is something of
  that first set up after the firmware. **Not found.**

**The mend:** the program looks whether the panel answers and resets it if
not (`docs/boot-splash.md`, "A panel that stays dark"). It writes what it saw
to `/run/gh0st-splash/report`. This covers the symptom, not the cause. The
cause would be worth finding in the panel driver.

## The boots with the mend, filmed

2026-11-30, build `e5be5bc`, two boots filmed at 30 frames a second.

- **The picture shows about 2 s after the power switch.** Before, the panel
  was a blank blue field for about 13 s.
- **The mend works at boot:** the report of the second read `the boot screen
  is up` at 7.16 s, `the panel did not answer: reset` at 7.47 s, `handing
  over` at 10.87 s, one reset.
- **A glitch in both:** for about 0.1 s a copy of the picture turned a
  quarter drew over the firmware's. Then about 0.6 s blank, in which the
  panel stayed dark until the reset, then the picture and its line.

| Second video | On the glass |
|---|---|
| to 12.74 s | the firmware's picture |
| 12.77 to 12.84 s | **the turned copy over it** |
| 12.88 to 13.45 s | blank |
| from 13.48 s | the picture, and the line |

The turned copy is the driver's first send, made before its set up, landing
in the panel with the firmware file's MADCTL 0xA0 where the driver writes
for 0x90. That also puts its address window outside the panel's memory,
which is the likely reason the panel then stayed dark, and why it never
happened when tried again on a running device. The file now ends with MADCTL
0x90, the value read from the driver on the device. **To confirm on a boot:**
no turned copy, no `did not answer` in the report, and a shorter blank. A
short one is still expected, as the driver resets the panel.

### Confirmed

Build `fddd949`, one boot: the user reports the glitch gone, and the report
reads only `the boot screen is up` (7.01 s) and `handing over` (11.02 s). **No
reset was needed.** So the file's MADCTL was the cause of both. The shell
started at 10.58 s. That boot was not filmed, so how long the blank now lasts
is not measured.

## Not checked

1. The blank's length now, and more boots than one.
2. What the file adds to the firmware's part of the boot.
3. Removing the blank left over would be a change in the panel driver: not
   to reset a panel the firmware has lit.
4. The image build, first-boot setup, another and a light palette.

## The earlier form, on the device

One boot of the loading animation, build `b8fd48f`, filmed at 24 frames a
second: our program lit the panel, so `activate` works, `fb_load` stayed
aside, and the way out played whole onto the lock screen. One frame of noise
showed as the panel was turned on. The unit started late, at 8.2 s, as it
waited for every mount; it now waits for `/home` alone.

## To take only this

The branch stands alone on `dev`. `run.rs` is also changed by the hold popup:
the four apply in the order of `topics.list`.
