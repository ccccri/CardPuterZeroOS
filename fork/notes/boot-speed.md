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

## The early panel: measured, and dropped

[early-panel.sh](../tools/early-panel.sh) brought the panel up two seconds
sooner. With the firmware's picture on screen, that only decided when the
line started to run. 2026-11-30, same programs and speed change, kernel
seconds:

| Early panel | Boot | `basic` | Linux has the panel | **Shell** | Boot screen hands over |
|---|---|---|---|---|---|
| on | 1 | 8.52 | not recorded | 10.47 | not recorded |
| on | 2 | 8.49 | 7.16 | 10.45 | 10.87 |
| on | 3 | 8.53 | 7.01 | 10.58 | 11.02 |
| off | 4 | 7.59 | 9.05 | **9.76** | 10.06 |
| off | 5 | 7.68 | 8.85 | **10.10** | 10.59 |

Boot 1 ran an older build of the boot screen; 1 and 2 were read over SSH, and
3 to 5 were written by [boot-record.sh](../tools/boot-record.sh), which lost
three more boots that were ended before its 30 s wait was over (it waits 8 s
now).

**Without the early panel** the system's services start about 0.9 s sooner,
the shell about half a second sooner, and the two settings do not overlap.
The price: the line runs for about 1.2 to 1.7 s, where it ran for about 4.
**It is off, and not part of any trial.** Why loading the panel early slows
the rest is not known: it was not looked into. Five boots on one device. No
boot needed the panel reset.

## Looked at, left alone

| | Why |
|---|---|
| File system checks (about 0.6 and 0.4 s) | safety |
| `systemd-binfmt` and its mount (about 0.6 s on `sysinit`'s path) | foreign binaries would stop running |
| The Store reading dpkg's status twice as it opens | 1.5 ms, not worth the change |
| The kernel's silence from 0.07 to 1.23 s | unknown. Needs a boot with `initcall_debug` |
| The firmware's own part, about 5 s | not measured from inside. An estimate from video |
