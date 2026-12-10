#!/bin/sh
# For a test system without systemd as the first process (scripts/check_install_linux.sh): answers the
# install command's one question about systemd-resolved, which runs as a plain process there. All else
# goes to the real systemctl. It is in /usr/local/bin, so sudo does not see it.
if [ "$*" = "is-active --quiet systemd-resolved" ]; then exec pgrep -f /usr/lib/systemd/systemd-resolved >/dev/null; fi
exec /usr/bin/systemctl "$@"
