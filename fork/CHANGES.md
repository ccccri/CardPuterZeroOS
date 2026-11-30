# Changes over upstream

An index, newest first. Each topic has a long page in [changes/](changes/),
with the reason, the user's feedback round by round, the code file by file,
what was tested and what was not. How we work is in [README.md](README.md).

**Upstream base on 2026-11-30:** `dev` at `a633047` (0.5.2 and seven commits
after it). Nothing has been sent upstream. No pull request is open.

| Topic | Page | Every changed line | State |
|---|---|---|---|
| Store: app page, screenshots ahead, system apps | [store.md](changes/store.md) | [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/store) | CI passed. Not run on a device. Root side never run on real apt |
| UI: hold popup | [hold-popup.md](changes/hold-popup.md) | [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/hold-popup) | CI passed. Not run on a device |
| UI: battery and Wi-Fi in the top bar | [status-bar.md](changes/status-bar.md) | [compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/status-bar) | CI passed. Pictures approved on the panel. Not run on a device |

## The three together

- **Branch:** `device`, upstream `dev` with the three topics merged. No work
  of its own. [Compare](https://github.com/ccccri/CardPuterZeroOS/compare/dev...device)
- **Tested:** at `4d1f372`,
  [ci](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46440790633) and
  [fork-build](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46440801237)
  passed. Not yet installed on a device. How to try it:
  [test-install.md](test-install.md)
- **Upstream:** not meant to be sent

## Designs and findings, no code

- [Boot splash: how the boot goes, and a design](notes/boot-splash.md)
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
