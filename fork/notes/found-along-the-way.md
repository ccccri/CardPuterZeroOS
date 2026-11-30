# Found along the way

Things seen in upstream code while working on something else. None is
changed here, and none is reported upstream yet.

## Media may cut the last frame of a looping GIF

- **Seen:** a four frame GIF with equal delays looked like it sped up at the
  end of each turn, on the device.
- **Read in code:** `native/av/player.cpp`. At the last packet the video
  thread drains the decoder and calls `end_()`. With `opt.loop`, `end_()`
  sets `seekTo = 0` at once, which seems not to wait for the last frame's
  duration.
- **Not done:** no timing was measured. The cause is an inference.
- **Worked around** in our test pictures with a spare frame at the end.

## The default terminal has no screen, and the docs name the old file

- `gh0st.terminal` picks the terminal. `config::is_secure` includes it, so it
  lives in `~/.config/gh0st/settings.json`. `docs/apps.md` still says
  `config.json`.
- No screen sets it. A row in Settings > Default apps looks like a small
  change. The open questions: how to tell which installed apps are terminals
  (`Categories` is not parsed, and the command must accept `-e`), that a
  terminal must draw on the panel without a graphical session, and how the
  sandbox should treat a third party one.

## The `10-installing` picture shows no progress

`crates/gh0st-store/examples/mockups.rs`, scene `10-installing`: in CI the
picture is an app page with no progress bar, on untouched `dev` too.

## A lock screen test can fail on a slow runner

- **Seen:** `the_unlock_slides_off_the_app_before_it_resumes`
  (`crates/gh0st/tests/lock_sim.rs`) failed once in CI on 2026-11-30 on
  `feat/store`, and passed when run again on the same commit. The commit
  before it had passed too, and the only difference was a comment. The branch
  does not touch the shell or the lock screen.
- **Read in code:** the test sends keys on a fixed timeline and counts the
  frames of a timed animation. A busy machine could upset either. The cause is
  an inference.
- **Not done:** not reproduced on purpose, and the test is not changed.
