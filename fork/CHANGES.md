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

## UI: battery with the percent inside, a Wi-Fi fan

- **Branch:** `feat/status-bar`, from upstream `dev` at `dbfb47f`
- **Diff:** https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/status-bar
- **Why:** the battery and its number took about twice the room, and the four
  signal bars read as mobile signal. On the panel a filled fan read far better
  than thin arcs, and bold digits better than one pixel strokes
- **Files:** `crates/gh0st-ui/src/widgets.rs` (battery, Wi-Fi fan, the bolt
  test replaced, a compile-time fit check),
  `crates/gh0st-ui/examples/mockups.rs` (new: each case at panel size),
  `docs/design.md` (what the bar shows)
- **Tested:** [ci](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46303226981)
  passed.
  [fork-build](https://github.com/ccccri/CardPuterZeroOS/actions/runs/46302855342)
  passed one formatting and test commit earlier, and its screenshots were
  looked at. Not run on a device
- **Cost on the device:** not measured
- **Upstream:** not sent. The battery's final style is still open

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
