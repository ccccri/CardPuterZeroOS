# Trying a build on a device

For a trial of the `device` branch on a CardputerZero that runs the release
it is built on. It **replaces programs, not packages**: no image, no apt.

## What it changes

- `/usr/bin/gh0st` and the ten other programs a `fork-build` holds, only
  where a program of that name is already installed.
- The three other names of `/usr/bin/gh0st`, which are hard links to it:
  `gh0st-helper`, `gh0st-askpass`, `gh0st-root-check` in `/usr/libexec`.
- A backup of what it replaces, in `/var/backups/gh0st-fork`.

It does not change packages, units, polkit files, drivers or user files. The
C++ camera and media helpers stay: nothing since the release changed them.

## Before

- SSH is on and works. It is the way back if the screen stays dark.
- The device runs the release the script names (`want`). It refuses another.
- Charge the battery, or plug in.

## Steps

On a computer: take `device-binaries` from a `fork-build` run of `device`,
unpack it into `gh0st-fork-test/`, add `fork/tools/install-test.sh`, and
copy the folder to the device's home. Then, on the device:

```sh
cd ~/gh0st-fork-test && sh install-test.sh check
```

```sh
cd ~/gh0st-fork-test && sudo sh install-test.sh install
```

```sh
sudo reboot
```

## Back to the release

```sh
cd ~/gh0st-fork-test && sudo sh install-test.sh rollback && sudo reboot
```

If a newer release has been installed meanwhile, the script refuses, because
the backup is older than the system. Then:

```sh
sudo apt-get install --reinstall gh0st gh0st-term gh0st-camera gh0st-media
```

## Updates while testing

A system update installs the release's packages over the test programs. That
is safe, and it ends the trial.

## One thing newer than the release

`device` is built on upstream `dev`, which is ahead of the 0.5.2 release. One
of those commits ("Backlight: dark is dark") comes with a patched driver in
the kernel packages, which this trial does not install. The program checks the
driver's version and keeps the old behaviour with the old driver.

## How the script was checked

On the device, as a normal user, on a copy of the programs in `/var/tmp`
(paths rewritten, no root): install, a second install, rollback, and a
damaged file. The four names stayed one file, the second install kept the
first backup, rollback gave back identical programs, and the damaged file
stopped the install with nothing changed. **The real install with root ran on one device
on 2026-11-30 and worked.** The rollback has not been run with root.

## The boot, in two trials

Do them one at a time, each with its own reboot, so a fault points at one
thing. Keep SSH on and the device charged. Each script's head says how to get
back without a network.

### 1. The panel earlier

Needs no new programs. `early-panel.sh` adds one unit.

```sh
sh early-panel.sh measure
```

```sh
sudo sh early-panel.sh on && sudo reboot
```

Measure again and compare. Check the keys, the brightness and the sound. To
undo: `sudo sh early-panel.sh off && sudo reboot`.

### 2. The animation

First install a build that holds `feat/boot-splash` (above), then:

```sh
cd ~/gh0st-fork-test && sudo sh splash-test.sh on && sudo reboot
```

To undo: `cd ~/gh0st-fork-test && sudo sh splash-test.sh off && sudo reboot`.
A rollback of the programs also brings the logo back, as the old binary does
not answer the drop-in's question; run `splash-test.sh off` as well, or the
unit fails once at each boot.

