#!/bin/sh
# [fork] A boot speed trial. Debian orders "Permit User Sessions" after the
# network, and the shell runs in the user's session, so the first screen waits
# for NetworkManager. Gh0st OS needs no network to draw it. This takes
# network.target out of that one ordering. NetworkManager starts as before,
# beside the session instead of ahead of it.
#
#   sh boot-speed.sh measure          times of the current boot (no root)
#   sudo sh boot-speed.sh on          takes effect next boot
#   sudo sh boot-speed.sh off         as before, next boot
#
# What changes for the user: the top bar may show the network a moment after
# the first screen, and an app opened at once may not find it yet. The same
# ordering also served shutdown, so an SSH session may be left hanging at a
# reboot instead of being closed.
#
# A drop-in can't remove an After=, so this writes a whole unit under /etc,
# made from the installed one. It hides later changes by systemd's package to
# that unit, until it is turned off.
set -eu

name=systemd-user-sessions.service
from=/usr/lib/systemd/system/$name
over=/etc/systemd/system/$name
mark="# [fork] boot-speed.sh"

root() {
    [ "$(id -u)" = 0 ] || { echo "run this with sudo" >&2; exit 1; }
}

at() { # unit, property: seconds since the kernel started
    v=$(systemctl show -p "$2" --value "$1" 2>/dev/null || true)
    case $v in
    '' | 0) echo "-" ;;
    *) awk -v v="$v" 'BEGIN { printf "%.2f", v / 1000000 }' ;;
    esac
}

measure() {
    shell=$(XDG_RUNTIME_DIR=/run/user/1000 systemctl --user show -p ActiveEnterTimestampMonotonic --value gh0st.service 2>/dev/null |
        awk '{ if ($1 > 0) printf "%.2f", $1 / 1000000; else printf "-" }')
    echo "speed override:  $([ -f $over ] && echo on || echo off)"
    echo "basic.target     $(at basic.target ActiveEnterTimestampMonotonic) s"
    echo "network.target   $(at network.target ActiveEnterTimestampMonotonic) s"
    echo "user sessions    $(at $name ActiveEnterTimestampMonotonic) s"
    echo "user@1000 ready  $(at user@1000.service ActiveEnterTimestampMonotonic) s"
    echo "shell started    $shell s"
    echo "NetworkManager   $(at NetworkManager.service ActiveEnterTimestampMonotonic) s"
    systemd-analyze 2>/dev/null | head -1
}

case ${1:-} in
on)
    root
    [ -f $from ] || { echo "no $from; nothing changed" >&2; exit 1; }
    if [ -f $over ] && ! grep -q -F -e "$mark" $over; then
        echo "$over is someone else's; nothing changed" >&2
        exit 1
    fi
    new=$(sed '/^After=/ s/ network\.target\([ ]\|$\)/\1/' $from)
    # Only that word goes: refuse if the unit is not what this was made for.
    if printf '%s\n' "$new" | grep -q '^After=.*network\.target' ||
        [ "$new" = "$(cat $from)" ]; then
        echo "$from does not order after network.target as expected; nothing changed" >&2
        exit 1
    fi
    printf '%s: network.target left out of After=. Remove with: boot-speed.sh off\n%s\n' \
        "$mark" "$new" >$over
    systemctl daemon-reload
    echo "on. Reboot to try it: sudo reboot"
    ;;
off)
    root
    if [ -f $over ] && grep -q -F -e "$mark" $over; then
        rm -f $over
        systemctl daemon-reload
    fi
    echo "off. The next boot is ordered as before."
    ;;
measure) measure ;;
*)
    echo "usage: sh boot-speed.sh measure | sudo sh boot-speed.sh on|off" >&2
    exit 2
    ;;
esac
