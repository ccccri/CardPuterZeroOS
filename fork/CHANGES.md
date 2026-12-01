# Changes over upstream

An index, newest first. Each topic has a long page in [changes/](changes/),
with the reason, the user's feedback round by round, the code file by file,
what was tested and what was not. How we work is in [README.md](README.md).

**Upstream base on 2026-11-30:** `dev` at `a633047` (0.5.2 and seven commits
after it). One pull request is open: the Wi-Fi fan,
[#27](https://github.com/therezor/CardPuterZeroOS/pull/27).

| Topic | Page | Every changed line | State |
|---|---|---|---|
| Boot: "M5Stack \| Gh0st OS" from the firmware to the lock screen | [boot-splash.md](changes/boot-splash.md) | [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/boot-splash) | CI passed. Works on one device: picture from the firmware to the lock screen |
| Store: app page, screenshots ahead, system apps | [store.md](changes/store.md) | [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/store) | CI passed. Pages used on one device. Root side never run on real apt |
| UI: hold popup | [hold-popup.md](changes/hold-popup.md) | [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/hold-popup) | CI passed. Approved running on one device |
| UI: battery and Wi-Fi in the top bar | [status-bar.md](changes/status-bar.md) | [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/status-bar) | CI passed. Approved running on one device |

## All together

- **Branch:** `device`, upstream `dev` with the topics merged. No work
  of its own. [Compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...device)
- **Tested:** `4d1f372` was installed on one device with the trial installer
  and used. Later heads: see the latest `ci` and `fork-build` runs of
  `device`. How to try it: [test-install.md](test-install.md)
- **Upstream:** not meant to be sent

## Fork: the patch model and its daily check

- **Why:** the user wants this work to follow upstream's releases by itself,
  and to hear of it at once when a patch stops applying
- **Files:** [patches.md](patches.md), `fork/topics.list`,
  `fork/tools/apply-patches.sh`, `.github/workflows/fork-patches.yml`, and a
  front page of our own, `README.md`
- **Upstream:** not meant to be sent

## Designs and findings, no code

- [Boot splash: how the boot goes, and a design](notes/boot-splash.md)
- [Boot speed](notes/boot-speed.md): measured, tried, left alone
- [Found along the way](notes/found-along-the-way.md): things seen in
  upstream code

## Fork: how we work, and cloud builds

- **Branch:** `main`, only in this fork
- **Why:** document each change, and build and see it without tools on the
  computer
- **Files:** `fork/` (these pages, pictures, the trial installer) and
  `.github/workflows/fork-build.yml`. No upstream file is changed
- **Settings on GitHub:** the `apt` workflow is disabled. To bring `dev` up to
  upstream, `os` is disabled for the sync and enabled again after, so the
  push does not replace this fork's `test-build` release
- **Upstream:** not meant to be sent

## Template for a new topic

```md
# <Area: what changed>

- **Branch:** `feat/<topic>`
- **Every changed line:** compare link
- **Based on:** upstream `dev` at `<commit>`
- **State:**

## Why
## What it does now
## How it was chosen
## Code, file by file
## Cost on the device
## Tests
## Not checked
## To take only this
```
