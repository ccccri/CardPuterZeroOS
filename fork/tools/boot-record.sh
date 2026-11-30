#!/bin/sh
# [fork] Writes down each boot's times by itself, so a comparison needs only
# reboots. A unit of the user's own: no root, and `off` removes it.
#
#   sh boot-record.sh on      from now on, one line a boot (and this boot now)
#   sh boot-record.sh show    the lines, and the middle value of each setting
#   sh boot-record.sh off     remove the unit; the lines stay
set -eu

here=$(cd "$(dirname "$0")" && pwd)
log=$here/boots.tsv
unit=$HOME/.config/systemd/user/gh0st-boot-record.service
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}

secs() { # unit property [--user]
    v=$(systemctl ${3:-} show -p "$2" --value "$1" 2>/dev/null || true)
    case $v in
    '' | 0) echo "-" ;;
    *) awk -v v="$v" 'BEGIN { printf "%.2f", v / 1000000 }' ;;
    esac
}

report() { # the splash report's time for a line holding $1, in seconds
    awk -v want="$1" 'index($0, want) { printf "%.2f", $1 / 1000; found = 1; exit } END { if (!found) printf "-" }' \
        /run/gh0st-splash/report 2>/dev/null || echo "-"
}

line() {
    id=$(cut -c1-8 /proc/sys/kernel/random/boot_id)
    if [ -f "$log" ] && grep -q "^$id	" "$log"; then
        return 0
    fi
    [ -f "$log" ] || printf 'boot\tearly\tsysinit\tbasic\tpanel_up\tshell\thandover\tfinished\tresets\n' >"$log"
    early=off
    [ -f /etc/systemd/system/gh0st-panel-early.service ] && early=on
    finished=$(secs graphical.target ActiveEnterTimestampMonotonic)
    resets=$(grep -c 'did not answer' /run/gh0st-splash/report 2>/dev/null || true)
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$early" \
        "$(secs sysinit.target ActiveEnterTimestampMonotonic)" \
        "$(secs basic.target ActiveEnterTimestampMonotonic)" \
        "$(report 'the boot screen is up')" \
        "$(secs gh0st.service ActiveEnterTimestampMonotonic --user)" \
        "$(report 'handing over')" \
        "$finished" "${resets:-0}" >>"$log"
}

show() {
    [ -f "$log" ] || { echo "no boots written down yet"; return 0; }
    cat "$log"
    echo
    for setting in on off; do
        n=$(awk -F'\t' -v s=$setting '$2 == s' "$log" | wc -l | tr -d ' ')
        [ "$n" = 0 ] && continue
        printf 'early=%s, %s boots, middle values:' "$setting" "$n"
        for col in 3:sysinit 5:panel_up 6:shell 7:handover; do
            awk -F'\t' -v s=$setting -v c=${col%:*} '$2 == s && $c != "-" { print $c }' "$log" | sort -n |
                awk -v name=${col#*:} '{ v[NR] = $1 } END { if (NR) printf "  %s %.2f", name, NR % 2 ? v[(NR + 1) / 2] : (v[NR / 2] + v[NR / 2 + 1]) / 2 }'
        done
        echo
    done
}

case ${1:-} in
on)
    mkdir -p "$(dirname "$unit")"
    cat >"$unit" <<UNIT
# [fork] boot-record.sh, a trial. Remove with: boot-record.sh off
[Unit]
Description=Boot test: write down this boot's times

# Waits for the boot to be over, writes one line, and is done.
[Service]
Type=simple
ExecStart=/bin/sh -c 'sleep 30; exec sh "$here/boot-record.sh" line'

[Install]
WantedBy=default.target
UNIT
    systemctl --user daemon-reload
    systemctl --user enable -q gh0st-boot-record.service
    line
    echo "on. This boot is written down; the next ones write themselves."
    ;;
off)
    systemctl --user disable -q gh0st-boot-record.service 2>/dev/null || true
    rm -f "$unit"
    systemctl --user daemon-reload
    echo "off. The lines stay in $log"
    ;;
line) line ;;
show) show ;;
*)
    echo "usage: sh boot-record.sh on|show|off" >&2
    exit 2
    ;;
esac
