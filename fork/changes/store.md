# Store: one scrolling app page, screenshots ahead, system apps

- **Branch:** `feat/store`
- **Every changed line:** https://github.com/ccccri/CardPuterZeroOS/compare/dev...feat/store
- **Based on:** upstream `dev` at `a633047` (0.5.2 and the commits after it)
- **State:** built and tested in CI. The app page and the System views were
  used on one device. **Removing and installing a system app has never run
  against a real apt**
- **Design in the project's own docs:** `docs/store.md`, updated in the branch

This branch holds three changes that share the Store's files. If upstream
wants them apart, they split along these three headings. System apps is the
one that adds root verbs and deserves the closest reading.

## 1. The app page

![Opened](../img/store-07-detail-update.png)
![Scrolled](../img/store-19-detail-scrolled.png)
![The foot](../img/store-20-detail-foot.png)

**Before.** The top bar said "Store AcidZero". Under it a fixed head said
"AcidZero" again, with "kurogedelic · 0.2.0 · 58 kB" and the pills. Only the
description scrolled, in what was left: four lines or so.

**The user's complaints.** The name twice. A fixed head eating the screen.
Wasted space. And it was not clear that the line under the name was the
author, and not a second title. M5's Store used the page better, because its
whole page scrolled (read in `CardputerZero/Store`,
`main/ui/appstore_pages.cpp`).

**Now.** One document scrolls under the top bar.

- Head, 80 px: a 44 px icon, the name in `title`, **"by"** and the author,
  "Version 0.2.0 · 58 kB", then one row of pills (Installed or Update first,
  then the flags), and a rule.
- The description, and what installing also adds, if anything.
- "Screenshots", up to six, two to a row.
- Package, Category, Licence.

**The top bar says "Store" alone while the head's name shows, and "Store
AcidZero" once it has scrolled away.** The name is never on screen twice.
The name in the bar is in the context style, as before.

A first design put the app's icon and name in the bar and had no head. It was
turned down: complex icons are mud at 14 px, and the author line then read as
the title.

**Code** (`crates/gh0st-store/src/app.rs`): `draw_detail` is rewritten and
lays out in pixels. `page_at` is how far the page is scrolled; `page_max` is
set while drawing, because only drawing knows the height. `scroll_page` moves
by `PAGE_STEP` (36 px) on Up and Down. `context()` returns an empty string
while `page_at` is under `NAME_GONE`. The page's `Scroll` is gone.

`Ui::wrap` is new in `gh0st-app`, a public door to the wrapping the SDK
already used, for pages that lay themselves out.

**The design lint is switched off while this page draws** (`lint::area(None)`,
then back). The lint flags text under the bars, and a scrolled page runs text
under them on purpose, clipped by the canvas. This also hides a real mistake
of that kind on this one page.

## 2. Screenshots come ahead

**Before.** A screenshot was fetched when the user opened it. Each new one
showed "Loading screenshot…".

**The user's wish.** Have them all ready by the time Shots is pressed,
without anything to watch.

**Now.** Opening an app's page starts the queue: one `curl`, then
`sha256sum`, then the next, with the same child process plumbing as before.
No thread, and nothing at idle once they are in. A thumbnail that has not
come is an empty frame with a faint symbol. The viewer's picture goes to the
head of the queue. A failure is remembered (`missed`) so it is not retried in
a loop; looking at that picture in the viewer tries again. Leaving the page
stops the queue; the fetch in flight ends in the cache.

**The cost, which upstream may weigh differently.** `docs/store.md` said
screenshots come only when the user opens them. Now a page glanced at
downloads up to six. The 4 MB cache cap stands. Memory holds up to six
147x78 pictures for the page and one full picture for the viewer.

**Code:** `start_shots`, `thumb`, `pump_shots`, `load_shot`, `fetched`.

## 3. System apps

![Home with the System tile](../img/store-01-home.png)
![The list](../img/store-21-system.png)
![A removable app](../img/store-22-system-removable.png)
![The terminal stays](../img/store-23-system-terminal.png)

**Before.** The Store could remove only apps in M5's catalog. The apps the
image ships were not listed anywhere in it.

**The user's wish.** Remove what can safely go, with sense; say what each one
does; never lose Settings, Updates and the like.

**What packaging allows** (read in `os/packages/`): Camera, Media and the
terminal are packages of their own, and Recorder is M5's package. **Files,
Text, Keyboard, Keyring, Settings, Updates and the Store are inside the
`gh0st` package** and can't be removed one at a time.

| App | Chips | Why |
|---|---|---|
| Camera, Media, Recorder | Hide, Reinstall, Open, Delete | own package |
| Terminal | Hide, Open | apps with `Terminal=true` run inside it, and home hides them without one |
| Files, Text, Keyboard | Hide, Open | inside `gh0st` |
| Keyring, Settings, Updates, Store | Open | the OS needs them, or others keep passwords there |

`gh0st.terminal` can point at another terminal (`docs/apps.md`), but no
screen sets it and none was tried, so the terminal stays.

**Colours say what happens.** After trying it on the device, the user asked
for one language for hidden: **yellow**. The Hide chip is yellow and so is
the Hidden pill it leaves (it was blue). The chip then reads Show, in the
palette's **green** (`Look::Restore`, `Chip::restore`), as it brings the app
back. Both are held. The green is the palette's `ok`, not its accent, which
is violet in some palettes.

![Hidden](../img/store-24-system-hidden.png)

**The list** tags the protected ones "Protected" and the others "Built in".
The words are drawn quietly on the name's line (`widgets::app_row_mark`,
`Ui::apps_marked`), because a tag cut each description short.

**Hide** writes the key Settings > Apps writes (`apps::stock_key`), so the two
screens agree and home reads it as it always did. It loses nothing, so its
chip is **yellow** and, like Delete, **held**. That needed a new chip style:
`Chip::caution()`, `Look::Caution`, `Look::CautionHold`.

**Chip width.** "Reinstall" is 54 px in the chips' face and a chip was 48 px.
Chips have no fill, so `bar_widths` now lets a chip's text take up to the full
56 px pitch of its key, and only when its word needs it. **This affects every
app**: a long chip word that used to be cut now shows whole.

### The root side. Please read this part with care

- **The list is fixed in code:** `store::SYSTEM_PACKAGES` in `gh0st-core`,
  holding `gh0st-camera`, `gh0st-media`, `m5cardputerzero-recorder`.
- Two new helper verbs, `store-system-remove PKG` and
  `store-system-install PKG`. **Both are gated by the password.** They parse
  only when `PKG` is on the list, so any other name is not a verb at all.
- Two new jobs for the engine, with the same check at parse time and **a
  third check in the engine** (`system_package`), which is what runs apt as
  root.
- No catalog, app, setting or argument can add a name.
- Unlike `store-remove`, these do not need the name in the signed catalog,
  because these packages are not in it. The fixed list takes that role.

**Remove:** `apt-get -s remove PKG` first. If apt would remove anything else,
nothing happens. Then `apt-get remove`, not `purge`: user files and package
settings stay.

**Install and Reinstall:** the lists are fetched if a day old. Then
`apt-get -s install --reinstall --no-remove PKG`. It stops with "Update Gh0st
OS first" if apt would remove anything, or would upgrade an installed
`gh0st` package other than `PKG`. Then the same command for real.
`--reinstall` also installs a package that is gone, so one verb serves both.
The packages come from the Gh0st OS apt source already on the device, signed
as updates are. On 2026-11-30 that source listed all three.

**Code:** `crates/gh0st-core/src/store.rs` (list, jobs),
`crates/gh0st/src/helper.rs` (verbs, gate, usage, test),
`crates/gh0st/src/store.rs` (`system_remove`, `system_install`,
`upgrades_ours_but`, `apt_one`), `crates/gh0st-store/src/system.rs` (new: the
eleven apps, their words, their kinds), `crates/gh0st-store/src/app.rs` (the
views and chips).

## Tests

CI passed. New tests:

- `system_apps_take_only_the_fixed_list` (helper): the verbs parse for a
  listed name and are gated, and do not parse for `gh0st`, `gh0st-term`,
  `gh0st-base`, `sudo`, a catalog app or `-y`.
- `only_the_fixed_list_is_removable_and_all_of_it_shows`: the page's table and
  the root list agree.
- `the_terminal_stays`.

Changed: `tests/flow.rs` presses Right once more, because the System tile
sits before All apps. `examples/mockups.rs` does the same in three scenes,
adds the image's packages to its dpkg status, draws a stand-in screenshot
when no art is given, and adds scenes 19 to 23. The design lint ran on every
scene.

## Speed

The user saw one long stall entering System, on the first use after the
install. It did not come back in a measurement on that device: the app run in
its sim over the real catalog, timed from the wake to the finished frame
(drawing and writing the PNG, not the panel flush).

| Step | Time |
|---|---|
| Home to the System list | 18 ms |
| Moving in the list | 22 to 24 ms |
| Home to All apps, with icons | 25 ms |
| Start of the app to its first frame, warm cache, 3 runs | 77 to 85 ms |

So the cause is **not known**. Candidates not tested: a cold SD card right
after a reboot, or other work at that moment. Opening the app reads dpkg's
status file twice now (once for the catalog's apps, once for the system
ones), a few milliseconds that could be one read.

## Not checked, in order of risk

1. **A real remove and install** of each of the three packages.
2. Whether a later system update puts a removed app back.
3. What home shows right after a remove, an install and a hide.
4. Recorder's reinstall from our source, at its version.
5. The screenshot queue on a real network, offline, and on a slow link.
6. Memory of the Store with a page of six screenshots.
7. The engine's new jobs have no run in `tests/store_sim.rs`. That would be
   the next test to write.

The scene `10-installing` shows no progress bar, here and in a build of
untouched `dev`, so that picture does not show the busy page.
