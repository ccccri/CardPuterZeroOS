# The boot screen

"M5Stack | Gh0st OS" in white on black, from the start of the boot until the
lock screen.

| Stage | Who draws | What shows |
|---|---|---|
| Before Linux | the Raspberry Pi firmware | the still picture |
| Linux has the panel | `gh0st splash` | the same picture, and a short line running under it |
| The shell is ready | the shell | the words leave, the mark moves to the middle, fills in the accent, and its four diamonds fly apart as a window onto the first screen (860 ms) |

It takes the place of the logo `fb_load` draws, which is on white.

**The firmware stage is not yet tried on a device.** The two Linux stages
were seen on one CardputerZero in an earlier form (a loading animation), which
is how the panel turned out to light from our own program.

## Pieces

| Piece | Where |
|---|---|
| The pictures | `crates/gh0st-ui/src/splash.rs` |
| The words, as designed | `assets/boot/words.png` (Inter, SIL OFL, as the rest) |
| The firmware's file | `crates/gh0st-ui/src/splash_file.rs` |
| Linux's program, and the shell's end | `crates/gh0st-shell/src/splash.rs` |
| The shell's call, before its first flush | `leave_splash` in `crates/gh0st-shell/src/run.rs` |
| The unit | `packaging/systemd/splash/gh0st-splash.service` |
| `fb_load` standing aside | `packaging/systemd/splash/fb_load-gh0st-splash.conf` |

## The firmware stage

Raspberry Pi's firmware can send a list of bytes to a panel before Linux
starts: `splash_screen=<file>` in `config.txt`, a file in the
[splashasm](https://github.com/raspberrypi/utils/tree/master/splashasm)
format. It can set up a bus, send bytes and wait. It has no loop, and a wait
holds the boot up, so it shows a still picture.

```sh
gh0st splash --firmware /boot/firmware/gh0st-splash.bin
```

writes the file with the same code that draws Linux's first frame, so the two
are the same to the pixel. `--firmware-source` writes the same steps as text
for the format's own assembler, which must give the same bytes.

- The panel's init commands are those of M5's
  `cardputerzero,st7789v_lcd.bin`, which Linux's driver sends.
- The picture is sent before the glass is turned on, so the noise the panel's
  memory holds at power on is not seen. That also lets M5's 120 ms wait after
  sleep out be 90 ms of waiting and the picture's 35 ms on the wire.
- The format is written as **version 1**, its first, so a firmware older than
  the newer versions reads it.
- **It ends with MADCTL 0x90**, the setting gh0st's driver writes with
  (`madctl_native`). The picture itself goes in 0xA0, M5's landscape. The
  change moves nothing on the glass. See below for why it matters.
- About 110 KB on the boot partition. What it adds to the boot is not
  measured.
- The picture is white only: the user's palette can't be read that early.

**Not known until tried:** whether the firmware on a CM0 shows it, and how
soon after power on.

**If the boot goes wrong:** the boot partition is FAT. Take the
`splash_screen=` line out of `config.txt` on any computer.

## The handover from the firmware

Linux's panel driver resets the panel when the mode is first set, so a short
blank is expected there. To keep it short, `gh0st splash` writes its first
frame into the framebuffer **before** it sets the mode (`Framebuffer::
activate`): setting the mode sends what the framebuffer holds. With no fbcon
(`fbcon=map:off`), nothing else sets the mode once `fb_load` stands aside.

## A panel that stays dark

**Seen on the first boot with the firmware's picture:** the picture showed,
and the glass went dark when Linux first set the panel up. The shell ran
behind it. The driver's `te_stats` read `period_ns 0` with 90 sends gone out
blind: the panel never pulsed. Its `reset` file brought it back.

**A likely cause, found in a video.** For a tenth of a second at the
handover the picture showed turned a quarter, over the firmware's own. In a
mode set the pipe's update runs before its enable, so the driver's first send
reaches a panel it has not set up. It sends along the scan lines, for MADCTL
0x90, and the firmware's file had left 0xA0. There that send asks for 320
rows of a memory that has 240 that way round. A panel that Linux finds in
sleep, or in 0x90, never sees this: on the same boot, once mended, three
resets and three disable and enable cycles all left it pulsing. The file now
leaves 0x90. **That this also ends the dark panel is not yet confirmed by a
boot.**

So the program looks, 0.5, 1.3 and 2.6 s after its first frame and once more
as it hands over: if the driver has sent frames and never timed a pulse, it
writes `reset` and draws the whole frame again. A healthy panel pulses every
20 ms and is left alone. What happened is in `/run/gh0st-splash/report`, which
any user can read. Seen to work at boot: one reset, 0.3 s after the first
frame, and the boot screen went on. It stays as a net.

## The handover to the shell

The program does not guess how long the boot is.

1. `gh0st splash` binds `/run/gh0st-splash/sock`, then waits for the panel.
2. The shell draws its first frame into its canvas, connects, and writes
   `ready`. It has not flushed it yet.
3. The program stops drawing, answers `done <ms>`, how long the line had run,
   and exits. **There is no minimum time**: the shell is never held.
4. The shell plays the way out onto its own frame, then flushes the frame.
   With animations off in the config it only flushes.

The way out is 860 ms between the shell being ready and the first screen. It
is `OUT_MS`.

## When something is off

| Case | What happens |
|---|---|
| No program running, or a shell restarted later | no socket, the shell draws at once |
| The shell is ready before the panel | the answer is `done -`, nothing is drawn over it |
| No answer in 1 s | the shell draws as if there were none |
| No shell in 30 s | the line stops, the picture stays, the program exits |
| First-boot setup is due | no boot screen from Linux, `fb_load` draws the logo as before |
| An older `gh0st` binary, or the unit disabled | `fb_load` draws the logo as before |

An older binary also can't write the firmware's file, but one already written
keeps showing.

## Root

The unit runs as root, for the panel early in the boot. It keeps one
capability, to read the user's `config.json` for the palette's name. That
file is the user's, so it is untrusted: a link is not followed, only a plain
file up to 64 KiB is read, and nothing leaves it but a name looked up among
the built-in palettes. A custom palette file gives Mint.

The socket takes any local caller. All a caller can do is end the boot screen.

## Cost, and the rules it bends

While Linux boots, the line redraws two rows of 96 pixels every 40 ms, and
the program looks for the panel every 50 ms until it appears. Both end with
the boot. The project allows no timer that runs while idle: these run only
while the device starts.
