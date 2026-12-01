# The patches

Our work is a short list of topics that go **on top of upstream** as patches.
Upstream's code is not edited in place and then kept: it is taken fresh, and
the patches are applied to it.

## What a patch is here

For each branch in [topics.list](topics.list), in order:

```sh
base=$(git merge-base origin/<topic> upstream/dev)   # the newest upstream code it holds
git diff "$base" origin/<topic>                      # what the topic itself changed
```

So a patch holds our lines and nothing of upstream's, even when the topic
branch was brought up to date by merging upstream into it.

`tools/apply-patches.sh <upstream-ref> <folder>` makes the patch files,
checks out `<upstream-ref>`, and applies them with `git apply --3way`, one
commit each. It stops at the first that doesn't apply and names the files
that clash. It also stops on an empty patch: upstream may have taken the
change, and then the topic should leave the list.

```sh
git remote add upstream https://github.com/therezor/CardPuterZeroOS.git
git fetch upstream && git fetch origin
fork/tools/apply-patches.sh upstream/dev /tmp/patches
```

To get the patch files only, take the `patches-dev` download from a
`fork-patches` run.

## The daily check

The workflow `fork-patches` runs every day, and by hand
(`gh workflow run fork-patches`). It has two targets.

| Target | Is | Runs when |
|---|---|---|
| `dev` | upstream `dev` | always: the early warning |
| `release` | upstream `main`, what devices run | the release holds all the upstream code our patches were written on. Until then it does nothing and says so |

For each target it applies the patches, then runs what upstream's `ci` runs:
format, clippy, every test, the static device build. When all pass it keeps
two downloads for 30 days: the patch files, and the device programs with the
trial installer. A run is skipped when neither upstream nor our topics
changed since the last good one (`force` runs it anyway).

It writes no branch and publishes nothing.

## Why the release waits today

On 2026-11-30 the release is 0.5.2, and the patches were written on upstream
`dev` seven commits later. Tried by hand, `feat/status-bar` and
`feat/hold-popup` apply to 0.5.2, and **`feat/store` clashes in
`crates/gh0st/src/helper.rs`**, which upstream changed after the release. The
next release that holds those commits turns the `release` target on. The trial
stopped there, so `feat/boot-splash` has not been tried on 0.5.2.

## Red since 2026-12-01: the boot screen

Upstream `dev` (`03422bd`) added a boot splash of its own and the same
network ordering change as our speed trial. `feat/boot-splash` now clashes in
`crates/gh0st/src/main.rs` and `os/packages/gh0st/stage.sh`. The other three
topics apply. It stays red until our boot screen is rebuilt on theirs, or
left out. The device builds from before still work.

## When it fails

GitHub marks the run red, the badge in the README turns red, and GitHub mails
the account that last changed the schedule, if its notifications are on.
Nothing is changed or published by a failure.

| Where it failed | Means | What to do |
|---|---|---|
| Apply the patches | upstream changed the same lines | merge upstream `dev` into the topic branch named, settle the clash, push |
| "changes nothing" | upstream has the change | take the topic out of `topics.list` |
| Format, Clippy, Test, Device build | the patch applies but no longer fits | fix it on the topic branch |

**One test is known to fail now and then**
([found along the way](notes/found-along-the-way.md#a-lock-screen-test-can-fail-on-a-slow-runner)).
If only that one is red, run the failed job again before looking further.

A topic is fixed on its own branch, never by editing a patch file. If two
topics clash with each other, the one later in the list takes the fix.

## What is not automatic

**Nothing reaches a device by itself.** A good run leaves programs to
download. Installing them is a step by hand with `sudo`
([test-install.md](test-install.md)). A system update from upstream's
repository replaces them with upstream's own, and the changes are gone until
the new build is installed. Making a package repository of our own, so that
updates carry the patches, would be a separate and much larger step: it needs
a signing key and its own safety work.

## GitHub's own limits

Scheduled workflows are off in a new fork until enabled, and GitHub turns a
schedule off after 60 days without activity in the repository. Look at the
badge now and then.
