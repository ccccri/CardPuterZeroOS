# Boot speed

What was measured, what is being tried, and what is left alone.

## The shell waits for the network

One boot, release services plus our two trials, kernel seconds:

| At | What |
|---|---|
| 8.84 s | `basic.target`: the system is ready for services |
| 10.79 s | NetworkManager has started |
| 11.01 s | `network.target` |
| 11.10 s | `systemd-user-sessions` |
| 12.25 s | `user@1000` |
| 12.31 s | the shell |

Debian orders `systemd-user-sessions.service` after `network.target`. The
shell is a user unit, so the first screen waits for NetworkManager. Gh0st OS
follows the network over netlink and needs none to draw.

**The trial,** [boot-speed.sh](../tools/boot-speed.sh): a copy of the unit in
`/etc/systemd/system` without that one word. A drop-in can't remove an
`After=`. It refuses to act if the installed unit is not what it expects.
**One boot, 2026-11-30:**

| | Before | With the trial |
|---|---|---|
| user sessions | 11.10 s | 8.65 s |
| `user@1000` | 12.25 s | 10.40 s |
| **the shell** | **12.31 s** | **10.47 s** |
| `network.target` | 11.01 s | 10.97 s |

About 1.8 s, and the network came when it did before. SSH worked after. The
shutdown side was not looked at.

Two more boots with it gave the shell at 10.47 and 10.45 s. As foreseen, the
top bar can show Wi-Fi struck through for a moment on the first screen, until
NetworkManager has joined. Seen on video by the user, who does not count it a
fault. Wi-Fi was connected and no unit had failed.

What it costs: the top bar may show the network a moment later; an app opened
at once may not find it; and the same ordering served shutdown, so an SSH
session may be left hanging at a reboot. NetworkManager still starts, beside
the session, and shares the CPU with it, so the gain will be less than the
gap.

If it holds, upstream would ship the unit from `gh0st-base`. It stays a trial
script until it is measured.

## The early panel

[early-panel.sh](../tools/early-panel.sh) brings the panel up at 6.55 s where
it came at 8.50 s. With the firmware picture on screen, that only decides
when the line starts to run. **Over single boots, `sysinit` came later with
it: 7.54 s without, 8.41 s with, 8.82 s with the animation too.** It may cost
more than it gives. It needs boots with and without before it stays.

## Looked at, left alone

| | Why |
|---|---|
| File system checks (about 0.6 and 0.4 s) | safety |
| `systemd-binfmt` and its mount (about 0.6 s on `sysinit`'s path) | foreign binaries would stop running |
| The Store reading dpkg's status twice as it opens | 1.5 ms, not worth the change |
| The kernel's silence from 0.07 to 1.23 s | unknown. Needs a boot with `initcall_debug` |
| The firmware's own part, about 5 s | not measured from inside. An estimate from video |
