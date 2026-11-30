#!/bin/sh
# [fork] A boot test: load the panel's drivers as early as systemd can, and
# time the boot before and after. It adds one unit and changes nothing else.
#
#   sh early-panel.sh measure          times of the current boot (no root)
#   sudo sh early-panel.sh on          add the unit; takes effect next boot
#   sudo sh early-panel.sh off         remove it
#
# If the device should not boot as it did: SSH in and run `off`. Without a
# network, put the card in a computer and add to the one line of
# cmdline.txt on the boot partition:  systemd.mask=gh0st-panel-early.service
set -eu

unit=gh0st-panel-early.service
path=/etc/systemd/system/$unit
# vc4 first: whoever registers first is DRM card0, and fb_load waits for the
# panel as card1. The rest is the panel's chain, in the order it needs it:
# I2C, the expander, the backlight it drives, SPI, the panel.
modules="vc4 i2c-bcm2835 m5ioe1 pwm_bl_m5stack spi-bcm2835 panel-mipi-dbi-m"

root() {
    [ "$(id -u)" = 0 ] || { echo "run this with sudo" >&2; exit 1; }
}

mono() { # unit property, as seconds since the kernel started
    v=$(systemctl show -p "$2" --value "$1" 2>/dev/null || true)
    case $v in
    '' | 0) echo "-" ;;
    *) awk -v v="$v" 'BEGIN { printf "%.2f s", v / 1000000 }' ;;
    esac
}

case ${1:-} in
on)
    root
    for m in $modules; do
        modinfo "$m" >/dev/null 2>&1 || { echo "no module $m; nothing changed" >&2; exit 1; }
    done
    cat >"$path" <<EOF
# [fork] Added by early-panel.sh, a boot test. Remove with: early-panel.sh off
[Unit]
Description=Boot test: load the panel's drivers early
DefaultDependencies=no
ConditionVirtualization=!container

# Not a oneshot: nothing waits for it, so a slow probe delays nothing else.
# It stays "active" once done: otherwise systemd starts it again when a later
# job pulls in sysinit.target, and measure shows that second start.
[Service]
Type=exec
RemainAfterExit=yes
ExecStart=/usr/sbin/modprobe -a $modules

[Install]
WantedBy=sysinit.target
EOF
    systemctl daemon-reload
    systemctl enable "$unit"
    echo "on. Reboot to try it: sudo reboot"
    ;;
off)
    root
    systemctl disable "$unit" 2>/dev/null || true
    rm -f "$path"
    systemctl daemon-reload
    echo "off. The next boot is as before."
    ;;
measure)
    echo "early unit:      $([ -e "$path" ] && echo on || echo off)"
    echo "  started        $(mono $unit InactiveExitTimestampMonotonic)"
    echo "fb_load started  $(mono fb_load.service InactiveExitTimestampMonotonic)"
    echo "fb_load done     $(mono fb_load.service ActiveEnterTimestampMonotonic)   (the panel is up and drawn)"
    echo "sysinit reached  $(mono sysinit.target ActiveEnterTimestampMonotonic)"
    u=$(id -u)
    [ "$u" = 0 ] && u=1000
    echo "shell started    $(XDG_RUNTIME_DIR=/run/user/$u systemctl --user show -p ActiveEnterTimestampMonotonic --value gh0st.service 2>/dev/null |
        awk '{ if ($1 > 0) printf "%.2f s", $1 / 1000000; else printf "-" }')"
    systemd-analyze 2>/dev/null | head -1
    echo "framebuffers:    $(tr '\n' ';' </proc/fb)"
    for c in /sys/class/drm/card?; do
        echo "  ${c##*/}  $(readlink -f "$c/device")"
    done
    echo "failed units:    $(systemctl --failed --no-legend --plain | awk '{ print $1 }' | tr '\n' ' ')"
    ;;
*)
    echo "usage: sh early-panel.sh measure | sudo sh early-panel.sh on|off" >&2
    exit 2
    ;;
esac
