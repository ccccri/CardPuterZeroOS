# How this fork works

This is a fork of [therezor/CardPuterZeroOS](https://github.com/therezor/CardPuterZeroOS).
Every change on top of it is written down here, so upstream can take any of
them. Upstream's rules apply too: `CLAUDE.md` and `CONTRIBUTING.md`.
Changes are made with the help of an AI assistant (Claude). Its commits carry
a `Co-Authored-By` line.

## Branches

| Branch | Holds |
|---|---|
| `dev` | A copy of upstream `dev`. No work of ours goes in directly |
| `main` | The front page (`README.md`), this folder, and our two workflows, on a copy of upstream's code as a fork has it |
| `feat/<topic>`, `fix/<topic>` | One topic each, branched from `dev` |
| `device` | `dev` with the topics to try on a device merged in. Nothing is written here directly |

A topic branch holds only its own change, so a pull request to upstream `dev`
carries nothing that is only for this fork.

## The front page

The repository's `README.md` is ours: that this is a fork, and **the list of
what it changes**, short enough to read on arrival. Upstream's own README is
not repeated. **Each new change adds its row there**, with how far it is
tested. The detail goes in `changes/`.

## Patches

The topics go on top of upstream as patches, and a daily workflow checks that
they still do: [patches.md](patches.md). A topic joins the build when it is
added to [topics.list](topics.list).

## Before anything goes upstream

Check the branch against all three of upstream's rule pages, not memory:
`CLAUDE.md`, `CONTRIBUTING.md` and `docs/testing.md`. Their `ci` does not
check all of it. Easy to miss: sizes and colour amounts belong in
`theme.rs`; sentences stay under about 25 words, in docs and comments too; a
new screen gets a mockup scene, so the design lint sees it; a public SDK
function goes in `docs/sdk.md`; and numbers for speed and memory (PSS) come
from a device.

## Speed

The user of this fork asked to look after speed as the work goes on. Measure
on a device before and after where it can be done, and say when it was not.

## Commits

- Small, one thing each. Subject as in upstream's log: `Area: what changed`.
- The body says why and how it was tested.

## Marks in the code

Every added or changed block gets a short comment that says why. Use the
comment sign of the language.

```rust
// [fork] Why this line is here.
one_changed_line();

// [fork begin] Why this block is here.
changed_block();
// [fork end]
```

A removed block leaves one `[fork] Removed: why` line. Files that take no
comments (JSON, images) are listed in `CHANGES.md` only. `git grep "\[fork"`
finds every mark.

Upstream may not want the marks. They can go in a last commit of their own
before a pull request, and the diff stays readable without them.

## The log

Each topic gets a page in [changes/](changes/) and a row in
[CHANGES.md](CHANGES.md), with a compare link that shows every changed line.
The pages are long on purpose: someone who was not there should be able to
take a change, question it or drop it. Pictures from the simulator are in
`img/`. Designs not yet written and things found in upstream code are in
`notes/`.

`fork/tools/` holds the trial installer, [test-install.md](test-install.md)
says how to use it.

## Checks and builds (GitHub Actions)

| Workflow | Use here |
|---|---|
| `ci` (upstream) | Format, clippy, tests, device build. Start it by hand on a topic branch |
| `fork-build` (ours) | Device binaries and simulator screenshots as downloads |
| `fork-patches` (ours) | Every day: do the patches still go on upstream, and pass its checks ([patches.md](patches.md)) |
| `os` (upstream) | The full SD card image, as a download. By hand, when needed. On `dev` a push also replaces this fork's `test-build` release |
| `apt` (upstream) | Disabled. It publishes the package repo and needs upstream's kind of signing key |

```sh
gh workflow run ci --ref feat/<topic>
gh workflow run fork-build -f ref=feat/<topic>
```
