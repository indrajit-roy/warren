#!/bin/sh
# Only for a test system in which systemd cannot run as the first process (Fedora 45 under Rosetta,
# see scripts/check_install_linux.sh). There, systemd-resolved runs as a plain process, and this
# file answers the one question of the install command about it. All else goes to the real
# systemctl. It is in /usr/local/bin, so only the user's commands see it, not sudo.
# Example: systemctl is-active --quiet systemd-resolved
if [ "$*" = "is-active --quiet systemd-resolved" ]; then
  exec pgrep -f /usr/lib/systemd/systemd-resolved >/dev/null
fi
exec /usr/bin/systemctl "$@"
