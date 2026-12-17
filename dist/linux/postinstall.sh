#!/bin/sh
# After install or upgrade (.deb configure, .rpm %post, Arch post_install).
# Never enables the unit for anyone: the app is per user, opt in.
cat <<'MSG'
ldap-app is installed. Each user who wants it runs once:

    systemctl --user daemon-reload
    systemctl --user enable --now ldap.service

and opens http://127.0.0.1:3300. Settings: ~/.config/ldap/env, written on
first start (`ldap-backend print-env-template` lists them all).
To start it for every user at login instead:

    systemctl --global enable ldap.service
MSG
exit 0
