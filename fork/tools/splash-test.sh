#!/bin/sh
# [fork] Turns the boot screen on or off on a device, for a trial. Run it
# from the folder of a fork-build that holds splash/, after install-test.sh
# has installed that build's programs. It adds a unit and a drop-in under
# /etc, and, on the boot partition, the firmware's picture and one line of
# config.txt (the old config.txt is kept beside it).
#
#   sh splash-test.sh status           what is in place (no root)
#   sudo sh splash-test.sh on          takes effect next boot
#   sudo sh splash-test.sh off         the logo is back next boot
#
# If the boot goes wrong: SSH in and run `off`. Without a network, put the
# card in a computer: on the boot partition, delete the splash_screen= line
# from config.txt, and add to the one line of cmdline.txt
#   systemd.mask=gh0st-splash.service
# fb_load then stays aside, so Linux shows nothing until the shell draws.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
unit=/etc/systemd/system/gh0st-splash.service
dropin=/etc/systemd/system/fb_load.service.d/gh0st-splash.conf
config=/boot/firmware/config.txt
picture=/boot/firmware/gh0st-splash.bin
line=splash_screen=gh0st-splash.bin

root() {
    [ "$(id -u)" = 0 ] || { echo "run this with sudo" >&2; exit 1; }
}

# config.txt without our line, written beside it and moved into place.
without_line() {
    grep -v -x -e "$line" -e "# \[fork\] splash-test.sh: the firmware's boot picture" "$config"
}

replace_config() { # the new text on stdin
    cat >"$config.new"
    # Never leave the device without a configuration.
    grep -q '^gpu_mem=' "$config.new" || { rm -f "$config.new"; echo "config.txt would lose its settings; left as it was" >&2; return 1; }
    mv "$config.new" "$config"
    sync
}

firmware_on() {
    [ -f "$config" ] || { echo "no $config" >&2; return 1; }
    if grep '^splash_screen=' "$config" | grep -q -v -x "$line"; then
        echo "config.txt names another splash_screen; left as it was" >&2
        return 1
    fi
    /usr/bin/gh0st splash --firmware "$picture.new"
    mv "$picture.new" "$picture"
    [ -f "$config.gh0st-backup" ] || cp "$config" "$config.gh0st-backup"
    { without_line; printf '%s\n' "# [fork] splash-test.sh: the firmware's boot picture" "$line"; } | replace_config
}

firmware_off() {
    if grep -q -x "$line" "$config" 2>/dev/null; then
        without_line | replace_config
    fi
    rm -f "$picture"
    sync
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
    echo "firmware: $(grep -q -x "$line" "$config" 2>/dev/null && echo "named in config.txt" || echo "not in config.txt"), picture $([ -f $picture ] && echo "$(wc -c <$picture) bytes" || echo none)"
    ready && echo "the installed gh0st has the animation"
    echo "the panel, this boot:"
    sed 's/^/  /' /run/gh0st-splash/report 2>/dev/null || echo "  no report"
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
    firmware_on
    echo "on. Reboot to see it: sudo reboot"
    ;;
off)
    root
    firmware_off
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
