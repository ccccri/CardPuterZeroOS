#!/bin/sh
# [fork] The whole boot trial in one command, from the folder of a
# fork-build: its programs, the boot screen (firmware and Linux), and the
# speed change. Each part has its own script, and its own way back.
#
#   sh boot-trial.sh check          what it would do (no root)
#   sudo sh boot-trial.sh on        then: sudo reboot
#   sudo sh boot-trial.sh off       boot as the release does; keeps the programs
#
# To put the release's programs back too: sudo sh install-test.sh rollback
set -eu

here=$(cd "$(dirname "$0")" && pwd)

case ${1:-} in
check)
    sh "$here/install-test.sh" check
    sh "$here/splash-test.sh" status || true
    sh "$here/boot-speed.sh" measure
    ;;
on)
    sh "$here/install-test.sh" install
    sh "$here/splash-test.sh" on
    sh "$here/boot-speed.sh" on
    echo
    echo "Everything is in place. Reboot: sudo reboot"
    ;;
off)
    sh "$here/splash-test.sh" off
    sh "$here/boot-speed.sh" off
    ;;
*)
    echo "usage: sh boot-trial.sh check | sudo sh boot-trial.sh on|off" >&2
    exit 2
    ;;
esac
