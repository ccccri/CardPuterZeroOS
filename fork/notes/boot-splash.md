# Boot splash: how the boot goes, and a design

**The note the work started from.** What followed is further down, and the
result is built:
[the change page](../changes/boot-splash.md) says what was done and what is
not tried. Where they differ, the code is right. Two things changed in the
building:

- **Loading the panel early is not done with `modules-load.d`.** `sysinit`
  waits for that step, so the expander's 0.8 s would hold back the whole
  boot. A separate unit that nothing waits for runs `modprobe` instead
  ([early-panel.sh](../tools/early-panel.sh)), with `vc4` first so the cards
  keep their numbers: `fb_load` expects the panel as `card1`. It is a trial
  on one device, not part of the patches.
- **The panel needs its mode set.** `fb_load` did that without saying so. The
  program asks for it itself.

Baseline for the early trial, 2026-11-30: `fb_load` done at 9.19 s, the shell
at 11.35 s, startup 11.29 s.

### The early trial, first boot

One boot with `early-panel.sh` on and the old programs, 2026-11-30:

| | Before | With the unit |
|---|---|---|
| `fb_load` done | 9.19 s | **7.49 s** |
| shell started | 11.35 s | 11.94 s |
| startup finished | 11.29 s | 11.87 s |

No unit failed, and the cards kept their numbers. **One boot each: not enough
to say the shell got slower, or how much of the gain holds.** The unit's start
time read as 8.07 s, after `fb_load` was done. It had no `RemainAfterExit`, so
the likely reading is that systemd started it a second time. That was not
confirmed from the system journal, which needs root. The script now keeps the
unit active.

The user filmed that boot. Times are the video's, and were matched to the
kernel's by taking the lock screen's first frame (19.83 s) as the shell's
start plus a little. That match is an estimate, good to about half a second.

| Video | On the panel |
|---|---|
| about 2 s | power switch |
| 3.17 s | the backlight lights: a plain dark blue field |
| 14.60 to 14.97 s | black for 0.37 s: the panel is set up (about 7.1 to 7.5 s of the kernel) |
| 14.97 to 19.8 s | the plain field again |
| 19.83 s | the lock screen |

**M5's logo is not seen in any frame** (every frame was compared). So on that
boot `fb_load` showed nothing that lasted. A likely reason, not checked: it
closes at once, and the empty framebuffer comes back over its picture.

The kernel log of that boot, saved with `sudo`: the early unit ran from 4.62
to 5.29 s, the expander's probe took **18 ms** (not the 0.7 s read above, so
shortening it is worth nothing), and the panel was up at **6.55 s** against
8.50 s before. The second start at 8.07 s is in the journal too.

What it means for the animation: from the panel's setup to the lock screen
there were about **4.9 s**. The blank before that, some 11 s from the
backlight, is firmware and early kernel, which a program of ours cannot draw
in.

## What the user wants

- No white M5Stack screen that flashes by and looks like a bug.
- An animation seen **from as early as possible**, for **at least a minimum
  time**, that **lasts as long as the boot does** when the boot is longer.
- It leaves with a pleasant transition into the lock screen.
- The diamonds follow the theme's accent.

## What happens today

`fb_load.service` runs `/usr/sbin/fb_load`, from M5's driver repository. It
draws a picture built into the program, the M5Stack logo **on a white
ground**, once, and exits. So the white screen is not left over from
anything: the image asks for it.

`fb_load` takes a BMP path as its argument. It turns the picture a quarter
turn, and its built-in BMP is 170x320, so a replacement is 170x320, RGB565.
It draws one still picture only.

### Measured on one device

CardputerZero, Gh0st OS 0.5.2, kernel `6.18.60+rpt-rpi-v8`, one warm card,
2026-11-30, `systemd-analyze` and unit timestamps. Times are from the start
of the kernel. Time in the firmware before it is **not** counted and not
measured.

| At | What |
|---|---|
| 2.9 s | userspace starts |
| 4.7 to 4.9 s | `systemd-modules-load` |
| 4.7 to 5.4 s | `systemd-udev-trigger` |
| 5.4 to 5.8 s | `systemd-udevd` starts |
| 5.84 s | `fb_load` starts, and waits for the panel |
| 9.28 s | `fb_load` is done: the logo is up |
| 10.3 to 11.4 s | `user@1000` |
| 11.4 s | `gh0st.service`, the shell, starts |
| 11.4 s in all | `Startup finished` |

So `fb_load` waits about 3.4 s for the panel, and **the logo is on screen for
a little over 2 s** before the shell draws. `hardware-facts.md` records an
older first boot with the panel at 8.5 s and the logo at 9.0 s.

### Why the panel is late: the kernel log

`dmesg` of the same device, a later boot (these are the kernel's own
seconds):

| At | What |
|---|---|
| 4.62 to 4.86 s | systemd loads the `drm` module |
| 5.87 s | `fb_load` starts and waits |
| **7.22 s** | `m5ioe1-gpio ... probe()`: the I2C expander's driver begins |
| 7.48 to 7.57 s | `vc4` binds |
| **7.95 to 8.01 s** | the expander answers and is ready, 0.73 s after its probe began |
| 8.49 s | `pwm-backlight` |
| **8.50 s** | the panel probes, and `fb0` exists |
| 8.92 s | `fb_load` has drawn |

The panel follows the backlight at once, and the backlight needs the
expander. So the panel waits for two things:

1. **The expander's driver starts late**, at 7.2 s, among the modules udev
   loads. The log doesn't say what it was waiting for before that.
2. **Its probe takes about 0.8 s** by itself, most of it before its first
   answer, which looks like a reset and a settle time in the driver.

Loading `i2c-bcm2835`, `m5ioe1`, `pwm_bl_m5stack`, `spi-bcm2835` and
`panel-mipi-dbi-m` by name at `systemd-modules-load`, which ends near 4.9 s
in the unit times above, could bring the panel up around **6 s** in place of
8.5. **That is an estimate from two different boots. It has not been tried.**
With the shell at 11.4 s it would give the animation about five seconds in
place of three.

## The design

### A small program of our own: `gh0st splash`

A new role of the multi-call binary. It draws on the panel's framebuffer with
`gh0st-ui`, so it shares the fonts, the colours and the drawing code.

- `gh0st-splash.service`: `DefaultDependencies=no`, wanted by
  `sysinit.target`, bound to the panel's device unit so it starts the moment
  the panel exists. It takes `fb_load`'s place.
- It draws about 20 to 30 frames a second **only while the device boots**.
  The project's rule is no timers at idle. This one ends with the boot.
- It writes rows that changed, as the shell does.

### The handover: who says "done"

The splash must not guess how long the boot is. The first screen says when it
is ready.

1. The splash listens on a Unix socket in `/run`.
2. The shell, and first-boot setup, connect once they have everything for
   their first frame, **before drawing it**, and send `ready`.
3. The splash waits until the minimum time has passed since **its own first
   frame**, finishes the turn it is on, plays the exit, lets go of the
   display, and answers `done`.
4. The shell draws. For the transitions that show the lock screen, the shell
   plays the exit itself: it is the one that has the lock screen's pixels.
   The splash then only has to hold its last frame until the shell takes
   over.

So: **shown time = the later of "boot done" and "minimum", plus the exit.**

### Failing safely

- No splash, or no answer in 2 s: the shell draws as today.
- No `ready` in 30 s: the splash shows a still frame and exits, so a broken
  boot is never hidden behind a spinner.
- Setup, low battery and emergency screens take the panel at once.
- The splash never holds DRM master past `done`. The shipped drop-in for
  `fb_load` already warns that holding it keeps the picture over the shell.

### The minimum time

One turn of the diamonds, **1.8 s** (four steps of 450 ms). On the measured
boot the panel comes up about 2 s before the shell, so this minimum would add
little or nothing. If the panel comes up much earlier, the animation simply
runs more turns. If a later change makes the panel come up late, the minimum
makes the boot longer by up to 1.8 s. That trade is the user's to make, and
it should be one number in one place.

### A bar that can't know

The boot has no measure of how far it is. The M5Stack design's bar runs toward
90% and slows as it goes: `0.9 * (1 - exp(-t / 1.1 s))`. It never stops and
never arrives early. On `ready` it closes the last part in about 0.2 s.

### The accent

The splash runs before any user session. It reads the palette's **name** from
the first user's `config.json`, read only, and looks it up in the palettes
built into the binary (`PALETTES` and `EARNED`). A name it does not know
gives the default. The file is the user's, so it is untrusted input: nothing
but that one name is used, and the read is capped in size. No colour is taken
from the file.

### Sound

The shell already plays `Sound::Boot` once a boot. It should start with the
exit, not before. A nicer chime is a separate wish.

## Starting earlier

In order of cost. Each needs measuring.

1. **Load the panel's chain early**, with a `modules-load.d` list in order:
   `i2c-bcm2835`, `m5ioe1`, `pwm_bl_m5stack`, `spi-bcm2835`,
   `panel-mipi-dbi-m`. It could move the panel from about 9 s toward 5 s.
   Cheap and easy to undo. It helps only if the wait is for modules to load
   and not for the hardware.
2. **Shorten the expander's own probe** (about 0.8 s), if its waits are
   longer than the chip needs. That is a change to M5's driver.
3. **An initramfs with the panel's modules.** Gh0st OS has none on purpose.
   It adds boot time of its own.
4. **Build the drivers into the kernel.** Our own kernel is a large cost for
   every update.
5. **Before Linux, in firmware: possible.** This page first said the stock
   firmware could not. That was wrong, see below. It gives a still picture.

**No promise of an animation from power on.** What is likely within reach is
an animation from some seconds into the kernel's boot.

### Drawing before Linux (found later on 2026-11-30)

The user's point: most of the dark wait is before the panel's Linux driver, so
an animation in Linux is seen for a few seconds only.

- Raspberry Pi announced early splash screens for SPI and I2C panels on
  2026-09-04, naming M5Stack's small CM0 computer as what prompted it:
  [the post](https://www.raspberrypi.com/news/configure-early-boot-splash-screens-for-spi-and-i2c-based-displays/).
  A script (SPI and I2C writes and delays) is assembled with
  [splashasm](https://github.com/raspberrypi/utils/tree/master/splashasm), and
  `splash_screen=<file>` in `config.txt` names it. The post calls it beta
  firmware. A third party's article says the panel lights about two seconds
  after power on.
- The official examples include an ST7789 at 170x320 with column offset 35,
  this panel's shape, on SPI0 with DC on GPIO25, this panel's wiring.
- M5's image does this with its own `start.elf`, `fixup.dat` and
  `CardputerZero_splash_custom.bin`, as a community build script shows
  ([jmas/cpzos](https://github.com/jmas/cpzos)).
- The **stock** `start.elf` on the test device (`raspi-firmware`
  1:1.20260915-1) contains the text `splash_screen`. So it may need neither
  M5's firmware nor the beta. **Not tried.**

Not known: whether this firmware honours the line on a CM0, whether the panel
needs anything over I2C first (its reset and backlight are on the M5IOE1; the
backlight is already lit at power on), and what the glass shows when Linux's
driver takes over. Delays in the script hold up the boot, so it is a place for
a still picture, not a loop.

### More on the firmware, the same day

- The stock `start.elf` on the device holds the option name `splash_screen`
  and the message `splash_screen: %s: No such file or directory`. So the
  stock firmware reads the line. **Still not tried.**
- The format has three things: set up a bus, send bytes, wait. No loop, and a
  wait holds the boot ([its README](https://github.com/raspberrypi/utils/tree/master/splashasm)).
  So no animation that runs while Linux starts. A short intro is possible, and
  each millisecond of it is added to the boot.

### Where the boot's time goes

One boot with both trials on, `systemd-analyze` and unit timestamps. Kernel
seconds.

| At | What |
|---|---|
| 2.4 s | the kernel runs `init` |
| 3.3 to 4.5 s | systemd starts and loads its units |
| 8.84 s | `basic.target` |
| 9.05 to 10.79 s | NetworkManager starts (1.74 s) |
| 11.01 s | `network.target` |
| 11.02 to 11.10 s | `systemd-user-sessions` |
| 11.10 to 12.25 s | `user@1000` |
| 12.31 s | the shell |

**The shell waits for the network.** Debian's `systemd-user-sessions.service`
is ordered after `network.target`, and the user's session after it. Gh0st OS
follows the network by netlink and needs none to draw its lock screen. Taking
`network.target` out of that ordering could give back **up to about 2 s**. A
drop-in can't remove an `After=`: it takes a copy of the unit in
`/etc/systemd/system`. **Estimated, not tried.** To check: SSH, the network
status in the bar at first frame, apps that expect a network at start.

Smaller, not measured as gains: `systemd-binfmt` and its mount sit on
`sysinit`'s longest path (about 0.6 s), and matter only to who runs foreign
binaries. The kernel's log is silent from 0.07 to 1.23 s; why needs a boot
with `initcall_debug`.

## The exits, drawn

| Name | What happens | Length |
|---|---|---|
| A | The bar closes, "M5Stack" rises and fades, the lock screen comes up from black | 0.62 s |
| B | The four diamonds light together, fly apart, and a diamond shaped window opens onto the lock screen | 0.72 s |
| C | The lock screen comes down over the splash like a blind, with an accent line on its edge: the unlock slide, backwards | 0.52 s |

A goes with the M5Stack splash and B with the diamonds. C goes with either.

**Chosen on 2026-11-30: B**, so the splash is the four diamonds, in the
theme's accent, one step every 450 ms. The choice was made on the drawn
concepts. Nothing of it is built or timed on a device.

Every frame of A and B changes most of the screen. A full frame takes about
17.4 ms on this SPI bus (`hardware-facts.md`), so 30 frames a second is
reachable, with little to spare for B. C moves a flat picture and is the
cheapest to get right. The lock screen already slides this way on unlock.

## Order of work

1. Try the early module list, and time the panel before and after.
2. `gh0st splash` with a still frame, then the handover, then the animation.
3. The chosen exit in the shell.
4. Starting earlier, with before and after numbers.
5. QEMU smoke test and a real first boot, setup included.
