#!/bin/sh
# [fork] Applies our topics, as patches, on top of any upstream commit.
#
#   fork/tools/apply-patches.sh <upstream-ref> <patch-dir>
#
# Run it in a clone that has the fork as `origin` and therezor's repository as
# `upstream`, both fetched. It leaves the work tree on <upstream-ref> with one
# commit for each topic of fork/topics.list, and writes each topic's patch
# into <patch-dir>. It stops at the first patch that doesn't apply, says which
# files clash, and exits 1.
#
# A topic's patch is what the topic changed and nothing else: the diff from
# the newest upstream commit it holds to its head. So it can go on a release
# that is older than the upstream code the topic was written against.
set -eu

[ $# -eq 2 ] || { echo "usage: apply-patches.sh <upstream-ref> <patch-dir>" >&2; exit 2; }
target=$(git rev-parse --verify "$1^{commit}")
mkdir -p "$2"
out=$(cd "$2" && pwd)
root=$(git rev-parse --show-toplevel)
list=$(grep -vE '^[[:space:]]*(#|$)' "$(dirname "$0")/../topics.list")

# Every patch is made first: checking out the target takes this folder away.
n=0
for topic in $list; do
    n=$((n + 1))
    base=$(git merge-base "origin/$topic" upstream/dev)
    file=$(printf '%s/%02d-%s.patch' "$out" "$n" "$(echo "$topic" | tr / -)")
    git diff --binary --full-index "$base" "origin/$topic" >"$file"
    [ -s "$file" ] || { echo "error: $topic changes nothing: upstream may have it. Take it out of topics.list" >&2; exit 1; }
    echo "$topic: $(git diff --shortstat "$base" "origin/$topic") (since upstream $(git rev-parse --short "$base"))"
done

cd "$root"
git checkout -q --detach "$target"
echo "on $(git log -1 --format='%h %s')"
n=0
for topic in $list; do
    n=$((n + 1))
    file=$(printf '%s/%02d-%s.patch' "$out" "$n" "$(echo "$topic" | tr / -)")
    if ! git apply --3way --index "$file"; then
        echo "error: $topic does not apply. These files clash:" >&2
        git diff --name-only --diff-filter=U | sed 's/^/  /' >&2
        exit 1
    fi
    git -c user.name=fork-patches -c user.email=fork-patches@invalid commit -q -m "fork: $topic"
    echo "applied $topic"
done
