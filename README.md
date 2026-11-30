# Gh0st OS, with a few changes

[![fork-patches](https://github.com/ccccri/CardPuterZeroOS/actions/workflows/fork-patches.yml/badge.svg)](https://github.com/ccccri/CardPuterZeroOS/actions/workflows/fork-patches.yml)

A fork of **[therezor/CardPuterZeroOS](https://github.com/therezor/CardPuterZeroOS)**,
Gh0st OS for the M5Stack CardputerZero. For what Gh0st OS is, how to install
it and how to build it, read **upstream's README**. This page lists only what
this fork changes.

The changes are kept as **patches on top of upstream**, one topic each, and
checked against upstream every day. They are made with the help of an AI
assistant (Claude), and judged on a real CardputerZero.

![Home with the new top bar](fork/img/home-new-bar.png)

## What is different

| Change | In short | Full page |
|---|---|---|
| **Top bar** | The battery is a pill with the percent inside. Wi-Fi is a filled fan in four steps, no longer bars that read as mobile signal | [status-bar](fork/changes/status-bar.md) |
| **Hold popup** | "Hold to exit" and "Hold for power": the capsule itself is the progress bar, and runs back down if you let go | [hold-popup](fork/changes/hold-popup.md) |
| **Store: app page** | The whole page scrolls. The author reads as the author, and the name is never shown twice | [store](fork/changes/store.md) |
| **Store: screenshots** | They load quietly as the page opens | [store](fork/changes/store.md#2-screenshots-come-ahead) |
| **Store: system apps** | A System section: what each app does, hide it, and remove or reinstall the few that can safely go | [store](fork/changes/store.md#3-system-apps) |

| **Boot screen** | "M5Stack \| Gh0st OS" from the firmware, a running line while Linux starts, then the mark opens onto the lock screen. Seen on a device, picture about 2 s after power on. A small glitch at the handover has a fix not yet tried | [boot-splash](fork/changes/boot-splash.md) |

**How far each is tested** is on its page. In short: CI passes, and the top
bar, the popup and the Store's pages have been seen running on one device.
**Removing and reinstalling a system app has not been tried on a device.**

## For the upstream developer

Everything is written to be taken, questioned or dropped one topic at a time.

- [The index of changes](fork/CHANGES.md), with a link to every changed line
  of each topic. Added and changed code carries a `[fork]` comment that says
  why.
- [The patches](fork/patches.md): how to get each topic as a `.patch` file,
  and how they are checked against your `dev` and your releases.
- Each topic is also a branch from your `dev`:
  [`feat/status-bar`](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/status-bar),
  [`feat/hold-popup`](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/hold-popup),
  [`feat/store`](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/store),
  [`feat/boot-splash`](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/boot-splash).
- Background: [how the boot was measured](fork/notes/boot-splash.md), and
  [things found along the way](fork/notes/found-along-the-way.md) in your code.

## Trying it

There are no releases or images here. [fork/test-install.md](fork/test-install.md)
tries a build on a device that runs Gh0st OS, and takes it off again. It is a
test tool: read it first.

## Licence

As upstream: MIT for the Rust code, see [LICENSE](LICENSE) and upstream's
README for the rest.
