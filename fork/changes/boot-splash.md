# Boot: M5Stack with Gh0st OS, from the firmware to the lock screen

- **Branch:** `feat/boot-splash`
- **Every changed line:** [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/boot-splash)
- **Based on:** upstream `dev` at `a633047`
- **State:** built, upstream's checks pass in CI. The firmware's file is the
  same bytes as Raspberry Pi's own assembler makes. **This form has not been
  booted.** An earlier form (a loading animation) was booted and filmed on
  one device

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

## Not checked

1. **Does the firmware show it?** On this CM0, with this firmware. And how
   soon after power on.
2. What the file adds to the firmware's part of the boot.
3. The handover when Linux's driver resets the panel: expect a short blank.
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
