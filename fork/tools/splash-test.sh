#!/bin/sh
# [fork] Turns the boot animation on or off on a device, for a trial. Run it
# from the folder of a fork-build that holds splash/, after install-test.sh
# has installed that build's programs. It adds a unit and a drop-in under
# /etc and changes nothing else.
#
#   sh splash-test.sh status           what is in place (no root)
#   sudo sh splash-test.sh on          takes effect next boot
#   sudo sh splash-test.sh off         the logo is back next boot
#
# If the screen should stay dark: SSH in and run `off`. Without a network,
# put the card in a computer and add to the one line of cmdline.txt on the
# boot partition:  systemd.mask=gh0st-splash.service
# fb_load then stays aside, so the screen is dark until the shell draws.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
unit=/etc/systemd/system/gh0st-splash.service
dropin=/etc/systemd/system/fb_load.service.d/gh0st-splash.conf

root() {
    [ "$(id -u)" = 0 ] || { echo "run this with sudo" >&2; exit 1; }
}

ready() {
    for f in gh0st-splash.service fb_load-gh0st-splash.conf; do
        [ -f "$here/splash/$f" ] || { echo "no splash/$f beside this script" >&2; return 1; }
    done
    /usr/bin/gh0st splash --probe 2>/dev/null || {
        echo "the installed gh0st has no boot animation: run install-test.sh install first" >&2
        return 1
    }
}

case ${1:-} in
status)
    echo "unit:     $([ -f $unit ] && echo present || echo none)"
    echo "enabled:  $(systemctl is-enabled gh0st-splash.service 2>/dev/null || true)"
    echo "drop-in:  $([ -f $dropin ] && echo present || echo none)"
    ready && echo "the installed gh0st has the animation"
    echo "this boot:"
    journalctl -b -u gh0st-splash.service --no-pager -q 2>/dev/null | tail -5
    ;;
on)
    root
    ready || exit 1
    install -m 644 "$here/splash/gh0st-splash.service" $unit
    install -D -m 644 "$here/splash/fb_load-gh0st-splash.conf" $dropin
    systemctl daemon-reload
    systemctl enable gh0st-splash.service
    echo "on. Reboot to see it: sudo reboot"
    ;;
off)
    root
    systemctl disable gh0st-splash.service 2>/dev/null || true
    rm -f $unit $dropin
    rmdir /etc/systemd/system/fb_load.service.d 2>/dev/null || true
    systemctl daemon-reload
    echo "off. The next boot shows the logo as before."
    ;;
*)
    echo "usage: sh splash-test.sh status | sudo sh splash-test.sh on|off" >&2
    exit 2
    ;;
esac
