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
