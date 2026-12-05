#!/bin/sh
# [fork] Puts a fork-build's programs on a CardputerZero for a trial, and
# takes them off again. It replaces only programs that are already there.
#
#   sh install-test.sh check            what it would do. Changes nothing
#   sudo sh install-test.sh install     back up, then replace
#   sudo sh install-test.sh rollback    put the backed up programs back
#
# Run it from the folder that holds the unpacked gh0st-device-binaries.
# Reboot after install or rollback. fork/test-install.md has the details.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
backup=/var/backups/gh0st-fork
# The release these programs are built to replace: the version BUILD.txt
# names, 0.5.2 for builds that name none. Programs alone, onto another
# version, could be older than the system they land on.
named=$(sed -n 's/^version: //p' "$here/BUILD.txt" 2>/dev/null || true)
want=${named:-0.5.2}+
# One file under four names: sudo's askpass, the root helper and the root
# check run by these paths. pkexec refuses a symlink, so they are hard links.
links="/usr/libexec/gh0st-helper /usr/libexec/gh0st-askpass /usr/libexec/gh0st-root-check"
names="gh0st gh0st-camera gh0st-files gh0st-keyboard gh0st-keyring gh0st-media
gh0st-settings gh0st-store gh0st-term gh0st-text gh0st-update gh0st-desktop"

die() {
    echo "error: $*" >&2
    exit 1
}

need_root() {
    [ "$(id -u)" -eq 0 ] || die "run it with sudo"
}

relink() {
    for l in $links; do
        if [ -e "$l" ]; then
            ln -f /usr/bin/gh0st "$l"
        fi
    done
}

# Copies beside the target, then renames over it: a program that is running
# keeps its old file, and a power cut never leaves half a program.
put() {
    install -o root -g root -m 755 "$1" "$2.fork-new"
    mv -f "$2.fork-new" "$2"
}

targets() {
    for n in $names; do
        if [ -f "/usr/bin/$n" ] && [ ! -L "/usr/bin/$n" ] && [ -f "$here/$n" ]; then
            echo "$n"
        fi
    done
}

verify() {
    [ -f "$here/SHA256SUMS" ] || die "no SHA256SUMS beside the script"
    (cd "$here" && sha256sum --quiet -c SHA256SUMS) || die "a file is damaged"
    for n in $(targets); do
        # An ELF file for aarch64: the magic, then machine 183 at byte 18.
        [ "$(od -An -tx1 -N4 "$here/$n" | tr -d ' ')" = 7f454c46 ] || die "$n is not a program"
        [ "$(od -An -tu1 -j18 -N1 "$here/$n" | tr -d ' ')" = 183 ] || die "$n is not for this CPU"
    done
}

# The firmware's boot picture, if this folder carries one. It lives on the
# boot partition, where config.txt's splash_screen= names it.
splash=/boot/firmware/gh0st-splash.bin
new_splash() {
    [ -f "$here/gh0st-splash.bin" ] && [ -f "$splash" ]
}

put_splash() {
    cp "$1" "$splash.new"
    mv -f "$splash.new" "$splash"
}

# The panel driver, if this folder carries one. It must be built for the
# running kernel; it loads at the next boot.
module=/lib/modules/$(uname -r)/extra/panel-mipi-dbi-m.ko
new_module() {
    [ -f "$here/panel-mipi-dbi-m.ko" ] && [ -f "$module" ]
}

check_module() {
    new_module || return 0
    case $(/usr/sbin/modinfo -F vermagic "$here/panel-mipi-dbi-m.ko") in
        "$(uname -r) "*) ;;
        *) die "the panel driver is not built for kernel $(uname -r). Nothing changed" ;;
    esac
}

put_module() {
    install -o root -g root -m 644 "$1" "$module.fork-new"
    mv -f "$module.fork-new" "$module"
}

version() {
    dpkg-query -W -f='${Version}' gh0st
}

show() {
    verify
    echo "installed gh0st: $(version)"
    sed 's/^/build /' "$here/BUILD.txt"
    echo "would replace:"
    for n in $(targets); do echo "  /usr/bin/$n"; done
    echo "would relink to /usr/bin/gh0st: $links"
    ! new_splash || echo "would replace the boot picture $splash"
    check_module
    ! new_module || echo "would replace the panel driver $module"
    case $(version) in
        "$want"*) echo "version: ok" ;;
        *) echo "version: NOT $want, install would refuse" ;;
    esac
}

do_install() {
    need_root
    verify
    case $(version) in
        "$want"*) ;;
        *) die "gh0st is $(version), these programs are for $want. Nothing changed" ;;
    esac
    [ -n "$(targets)" ] || die "nothing to replace"
    check_module
    # The first backup is the one that matters: a second install must never
    # save our programs over the release's.
    if [ ! -f "$backup/VERSION" ]; then
        mkdir -p "$backup/bin"
        for n in $(targets); do cp -p "/usr/bin/$n" "$backup/bin/$n"; done
        (cd "$backup/bin" && sha256sum gh0st* >../SHA256SUMS)
        version >"$backup/VERSION"
        echo "backed up the release's programs to $backup"
    else
        echo "keeping the backup already in $backup ($(cat "$backup/VERSION"))"
    fi
    for n in $(targets); do put "$here/$n" "/usr/bin/$n"; done
    if new_splash; then
        [ -f "$backup/gh0st-splash.bin" ] || cp "$splash" "$backup/gh0st-splash.bin"
        put_splash "$here/gh0st-splash.bin"
    fi
    if new_module; then
        mkdir -p "$backup"
        [ -f "$backup/panel-mipi-dbi-m.ko" ] || cp "$module" "$backup/panel-mipi-dbi-m.ko"
        put_module "$here/panel-mipi-dbi-m.ko"
    fi
    relink
    sync
    echo "installed. Reboot now: sudo reboot"
}

do_rollback() {
    need_root
    [ -f "$backup/VERSION" ] || die "no backup in $backup"
    # An update since the install put newer programs there already. Putting
    # the old ones back would then be a downgrade.
    [ "$(version)" = "$(cat "$backup/VERSION")" ] ||
        die "gh0st is now $(version), the backup is $(cat "$backup/VERSION"). Use: apt-get install --reinstall gh0st gh0st-term gh0st-camera gh0st-media"
    (cd "$backup/bin" && sha256sum --quiet -c ../SHA256SUMS) || die "the backup is damaged"
    for f in "$backup"/bin/gh0st*; do put "$f" "/usr/bin/$(basename "$f")"; done
    [ ! -f "$backup/gh0st-splash.bin" ] || put_splash "$backup/gh0st-splash.bin"
    [ ! -f "$backup/panel-mipi-dbi-m.ko" ] || put_module "$backup/panel-mipi-dbi-m.ko"
    relink
    sync
    echo "the release's programs are back. Reboot now: sudo reboot"
}

case ${1:-} in
    check) show ;;
    install) do_install ;;
    rollback) do_rollback ;;
    *) die "usage: install-test.sh check | install | rollback" ;;
esac
