# The boot animation

Four diamonds in the theme's accent, one lit and the others fading behind it,
one step every 450 ms. When the first screen is ready they light together,
fly apart, and a diamond shaped window opens onto it (720 ms).

It takes the place of the logo `fb_load` draws, which is on white.

**Seen on one CardputerZero**, filmed: the panel lit, the diamonds ran and
the way out opened onto the lock screen. One frame of noise showed on part of
the glass just before the first diamonds, as the panel was turned on. First
boot, setup and the image build are not tried.

## Pieces

| Piece | Where |
|---|---|
| The pictures | `crates/gh0st-ui/src/splash.rs` |
| The program, and the shell's end of the handover | `crates/gh0st-shell/src/splash.rs` |
| The shell's call, before its first flush | `leave_splash` in `crates/gh0st-shell/src/run.rs` |
| The unit | `packaging/systemd/splash/gh0st-splash.service` |
| `fb_load` standing aside | `packaging/systemd/splash/fb_load-gh0st-splash.conf` |

## The handover

The animation does not guess how long the boot is.

1. `gh0st splash` binds `/run/gh0st-splash/sock`, then waits for the panel.
2. The shell draws its first frame into its canvas, connects, and writes
   `ready`. It has not flushed it yet.
3. The animation waits until it has shown for 1.8 s, one turn, stops drawing,
   answers `done <step>` and exits.
4. The shell plays the way out from that step onto its own frame, then
   flushes the frame. With animations off in the config it only flushes.

So the animation shows for the later of "the shell is ready" and 1.8 s, and
then the way out. The 1.8 s can make the boot longer when the panel comes up
late. It is `MIN_MS`, one number.

## When something is off

| Case | What happens |
|---|---|
| No animation running, or a shell restarted later | no socket, the shell draws at once |
| The shell is ready before the panel | the answer is `done -`, nothing is drawn over it |
| No answer in 3.3 s | the shell draws as if there were none |
| No shell in 30 s | the four stop, dim, and the program exits |
| First-boot setup is due | no animation, `fb_load` draws the logo as before |
| An older `gh0st` binary, or the unit disabled | `fb_load` draws the logo as before |

## The panel

With no fbcon (`fbcon=map:off`), writes to the framebuffer reach the glass
only once something has set the mode, which `fb_load` did through DRM. The
program asks for it with a forced `FBIOPUT_VSCREENINFO` (`Framebuffer::
activate`). On the one device tried, that lit the panel. If a screen stays
dark until the shell draws, this is where to look.

The panel is found by its name in `/proc/fb`, as `/dev/fb_lcd` is udev's and
may not exist yet.

## Root

The unit runs as root, for the panel early in the boot. It keeps one
capability, to read the user's `config.json` for the palette's name. That
file is the user's, so it is untrusted: a link is not followed, only a plain
file up to 64 KiB is read, and nothing leaves it but a name looked up among
the built-in palettes. A custom palette file gives Mint.

The socket takes any local caller. All a caller can do is end the animation.

## Rules it bends

The project allows no timer that runs while idle. This one draws one frame in
450 ms and looks for the panel every 50 ms until it appears. Both end with
the boot.
