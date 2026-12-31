#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Staging installer. Keep the Auth domain separate from Toolkit gettext.
set -eu
src=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
: "${PREFIX:=/usr}" "${DESTDIR:=}"
for po in "$src"/po/*.po; do
    lang=${po##*/}; lang=${lang%.po}
    dir="$DESTDIR$PREFIX/share/locale/$lang/LC_MESSAGES"
    install -d -- "$dir"
    tmp=$(mktemp "$dir/.lawn-auth-catalog.XXXXXX")
    trap 'rm -f -- "$tmp"' EXIT HUP INT TERM
    msgfmt --check --output-file="$tmp" -- "$po"
    chmod 0644 "$tmp"
    mv -f -- "$tmp" "$dir/lawn-auth.mo"
    trap - EXIT HUP INT TERM
done
