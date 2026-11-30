# Changes over upstream

Newest first. One entry per topic. How we work is in [README.md](README.md).

## Template

```md
## <Area: what changed>

- **Branch:** `feat/<topic>`, from upstream `dev` at `<commit>`
- **Diff:** https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/<topic>
- **Why:**
- **Files:** path, and what changed in it
- **Tested:** CI run, simulator, device. Say what was not tested
- **Cost on the device:** memory, speed, idle wakeups
- **Upstream:** not sent, or the pull request link
```

## Fork: both UI changes together, to try on a device

- **Branch:** `device`, upstream `dev` with `feat/status-bar` and
  `feat/hold-popup` merged. No work of its own
- **Tested:** [ci](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46430801387)
  and [fork-build](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46430807210)
  passed. Not yet installed on a device
- **Upstream:** not meant to be sent

## UI: a hold popup that is its own progress bar

- **Branch:** `feat/hold-popup`, from upstream `dev` at `dbfb47f`
- **Diff:** https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/hold-popup
- **Why:** the thin bar under the toast's text looked tacked on. Now the
  capsule is the progress: a badge grows into the fill and the words change
  colour as it passes. Chosen among four drawn looks
- **Files:** `crates/gh0st-ui/src/widgets.rs` (`hold_popup`),
  `crates/gh0st-app/src/runtime.rs` (Esc to leave an app),
  `crates/gh0st-shell/src/run.rs` (Esc held on home, and its hint),
  `crates/gh0st-ui/examples/design.rs` (pictures), `docs/design.md`.
  Keys held on the action bar, the other hints and the banners are unchanged
- **Tested:** [ci](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46429534332)
  and [fork-build](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46429539879)
  passed, and the popup's pictures were looked at. No new test of its own.
  Not run on a device: the animation and its speed are not checked
- **Cost on the device:** not measured. Each frame of the hold blends the
  whole screen once and draws the words once per row of the fill
- **Upstream:** not sent

## UI: battery with the percent inside, a Wi-Fi fan

- **Branch:** `feat/status-bar`, from upstream `dev` at `dbfb47f`
- **Diff:** https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/status-bar
- **Why:** the battery and its number took about twice the room, and the four
  signal bars read as mobile signal. On the panel a filled fan read far better
  than thin arcs, and bold digits better than one pixel strokes. A 25x13 pill
  looked heavy there, so it is 23x11
- **Files:** `crates/gh0st-ui/src/widgets.rs` (battery, Wi-Fi fan, the bolt
  test replaced, a compile-time fit check),
  `crates/gh0st-ui/examples/mockups.rs` (new: each case at panel size),
  `docs/design.md` (what the bar shows)
- **Tested:** [ci](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46422618636)
  and [fork-build](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46422624320)
  passed on the last commit, and the screenshots were looked at. Not run on a
  device: only the pictures were viewed on its screen
- **Cost on the device:** not measured
- **Upstream:** not sent. The lower pill was approved from its pictures on the panel

## Fork: how we work, and cloud builds

- **Branch:** `main`, only in this fork
- **Why:** document each change, and build and see it without tools on the
  computer
- **Files:** `fork/README.md`, `fork/CHANGES.md`,
  `.github/workflows/fork-build.yml`. No upstream file is changed
- **Tested:** on upstream `dev` at `dbfb47f`:
  [ci](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46289626297) and
  [fork-build](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46289629485)
  passed. The built files were not opened or run on a device
- **Upstream:** not meant to be sent
