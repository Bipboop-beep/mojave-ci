#!/bin/bash
# proton.sh PROGRAM [ARGS...]: runs a Windows program under Proton in the Steam Linux Runtime, its
# output on this terminal (`proton runinprefix`). The tools in research/ that run or watch the
# original program use it where the game is installed on Linux.
#
#   PROTON_DIR      Proton's folder (holds `proton`), e.g. steamapps/common/Proton - Experimental
#   RUNTIME_DIR     the Steam Linux Runtime's folder (holds `_v2-entry-point`), e.g.
#                   steamapps/common/SteamLinuxRuntime_4
#   PROTON_PREFIX   the prefix folder (made on first use). A folder of the tools' own, never the
#                   one Steam made for the game.
#   PROTON_RW       more folders the program may write, colon-separated. The working folder and
#                   the prefix always are.
#   PROTON_RO       folders it may only read, colon-separated (the game folder)
#   PROTON_APP      the Steam app id Proton is told (default 0: no game; 22380 is the game)
#   PROTON_DISPLAY  1 passes the display on (the game needs one; console tools run without)
#   STEAM_DIR       the Steam client's folder (default ~/.local/share/Steam). Proton only reads it;
#                   Steam need not run and is not started.
#
# Linked as `wine` (a link of that name in a folder in front of PATH), it serves scripts that call
# `wine`, research/nv-oracle/tests/run-wine-tests.sh for one: the line Proton's wine writes to
# stderr at every start is then left out, since those scripts read a program's stderr. Under its
# own name the script is replaced by the runtime, so a caller that ends its child ends the program.
set -u
: "${PROTON_DIR:?the Proton folder}" "${RUNTIME_DIR:?the Steam Linux Runtime folder}" "${PROTON_PREFIX:?the prefix folder}"
[ -x "$PROTON_DIR/proton" ] || { echo "proton.sh: no proton in $PROTON_DIR" >&2; exit 2; }
[ -x "$RUNTIME_DIR/_v2-entry-point" ] || { echo "proton.sh: no _v2-entry-point in $RUNTIME_DIR" >&2; exit 2; }
mkdir -p -- "$PROTON_PREFIX" || exit 2
unset WINEARCH WINEPREFIX WINEDEBUG
[ "${PROTON_DISPLAY:-0}" = 1 ] || unset DISPLAY WAYLAND_DISPLAY
app=${PROTON_APP:-0}
export STEAM_COMPAT_CLIENT_INSTALL_PATH=${STEAM_DIR:-$HOME/.local/share/Steam}
export STEAM_COMPAT_DATA_PATH=$PROTON_PREFIX STEAM_COMPAT_TOOL_PATHS="$PROTON_DIR:$RUNTIME_DIR"
export STEAM_COMPAT_APP_ID=$app SteamAppId=$app SteamGameId=$app
export WINEDEBUG=${PROTON_WINEDEBUG:--all} PROTON_LOG=${PROTON_LOG:-0}
export PRESSURE_VESSEL_FILESYSTEMS_RW="$PROTON_PREFIX:$PWD${PROTON_RW:+:$PROTON_RW}"
[ -z "${PROTON_RO:-}" ] || export PRESSURE_VESSEL_FILESYSTEMS_RO=$PROTON_RO
if [ "$(basename -- "$0")" = wine ]; then
    { "$RUNTIME_DIR/_v2-entry-point" --verb=run -- "$PROTON_DIR/proton" runinprefix "$@" 2>&1 >&3 3>&- |
        grep -v --line-buffered -x 'ntsync: up and running\.' >&2 3>&-; exit "${PIPESTATUS[0]}"; } 3>&1
fi
exec "$RUNTIME_DIR/_v2-entry-point" --verb=run -- "$PROTON_DIR/proton" runinprefix "$@"
