#!/bin/bash
# nv-call.sh ARGS...: nv-call.exe under Proton, for `NV_CALL` of nv-pure (research/nv-oracle).
# NV_CALL_DIR is the folder that holds nv-call.exe and nv_call_engine.dll; the files named in the
# arguments must lie in it or in a folder of PROTON_RW. The rest as proton.sh.
set -u
cd -- "${NV_CALL_DIR:?the folder of nv-call.exe}" || exit 2
exec "$(dirname -- "$(readlink -f -- "$0")")/proton.sh" nv-call.exe "$@"
