#!/bin/bash
# game-ini-sections.sh [OUT]: writes MCI's four [mojave-ci ...] sections of Fallout.ini, each key
# with its one comment line above it, from crates/host/data/game_ini.tsv (default OUT:
# distribution/mojave-ci-sections.ini: the block Play.exe puts into a Fallout.ini that has none, as
# it is: at the top, or at the end of a file that starts with a UTF-8 byte order mark; and the one
# the docs name). Its values are the table's, the built-in defaults of
# a play run. The [mojave-ci Fixes] lines are written commented out, so sPreset
# decides until a player removes the ; in front of one. Keys the game never reads are not written.
# crates/host's game_ini tests check the file against the table; run this after changing the table.
set -e
ROOT="$(dirname "$0")/.."
TABLE="$ROOT/crates/host/data/game_ini.tsv"
OUT="${1:-$ROOT/distribution/mojave-ci-sections.ini}"
{
  echo "; MCI's own options. Only MCI reads these sections; the original game never asks for them."
  echo "; Lines starting with ; are notes. A key MCI does not know is passed over, as the game does."
  awk -F'\t' '
    { sub(/\r$/, "") }
    /^#/ || NF == 0 { next }
    {
      if ($1 != section) {
        print ""
        print "[" $1 "]"
        section = $1
        if ($1 == "mojave-ci Fixes")
          print "; Each fix follows sPreset. Remove the ; in front of a line to turn that one fix on (1) or off (0)."
      }
      print "; " $5
      print (($1 == "mojave-ci Fixes") ? ";" : "") $2 "=" $4
    }' "$TABLE"
} > "$OUT"
