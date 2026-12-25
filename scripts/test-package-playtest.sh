#!/bin/sh
# Runs scripts/package-playtest.sh whole on this checkout with stand-ins for the two programs it
# would build (--use-built: no Rust build), and checks the archive it makes: every step after the
# build (the licence checks on cargo tree's real list, the staging, the notices copy, BUILD.txt,
# the archive and its listing) runs as in a real package. The stand-in package-check passes
# everything, so its own checks are not tested here (scripts/package-check has its tests).
#
#   sh scripts/test-package-playtest.sh linux-x86_64|macos-arm64 [--checker BUILT-PACKAGE-CHECK]
#
# Needs a clean checkout (the script refuses another), cargo (for cargo tree; nothing is built), git
# and tar. CI runs it on Linux without --checker (.github/workflows/check.yml).
#
# The stand-in package-check writes down the arguments it was given: every needle of
# scripts/package-needles.txt must reach it byte for byte after a --needle, also from a copy of the
# list with CRLF line ends and no line end after its last needle (a local clone of this checkout,
# committed there, never pushed). With --checker, the real package-check is also run with those
# needles over a file holding a Windows user folder in UTF-16, which it must refuse.
#
# The same for what tells a program built with the script extender or one of its plugins: their
# crates' source paths (scripts/package-program-needles.txt) and, while the game program has tables
# of them, their switches (the third column of crates/host/data/extenders/*.tsv). Each must reach
# package-check after a --program-needle. A checkout whose tables hold no row, or that has none, is
# still packed and still searched for the paths; one with a table that cannot be read or with a
# row without a name is refused, and so is one whose list is empty or gone. With --checker the
# real package-check must refuse a program holding any one path or switch.
set -eu

system=${1-}
case $system in
linux-x86_64 | macos-arm64) ;;
*) echo "usage: $0 linux-x86_64|macos-arm64 [--checker FILE]" >&2; exit 2 ;;
esac
checker=''
if [ "${2-}" = --checker ]; then
    checker=${3-}
    [ -x "$checker" ] || { echo "test-package-playtest.sh: no package-check at $checker" >&2; exit 2; }
fi
here=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
# Ended early: the shells of the chains of cases in the background (below) are stopped too; a
# command one of them had started may run on until it ends.
pids=''
trap 'kill $pids 2>/dev/null; exit 1' HUP INT TERM

# The stand-ins in $tmp: the programs, and a package-check that says yes and writes down its
# arguments.
standins() {
    mkdir -p -- "$tmp/target/release"
    printf '#!/bin/sh\necho stand-in program\n' >"$tmp/target/release/nv-viewer"
    printf '#!/bin/sh\necho stand-in launcher\n' >"$tmp/target/release/nv-rs"
    printf '#!/bin/sh\nprintf "%%s\n" "$@" >"$0.args"\nexit 0\n' >"$tmp/target/release/package-check"
    chmod 755 "$tmp/target/release/nv-viewer" "$tmp/target/release/nv-rs" "$tmp/target/release/package-check"
    recorded=$tmp/target/release/package-check.args
}

failed=0
check() { # NAME, then a command that must succeed
    what=$1
    shift
    if "$@"; then
        printf 'ok   %s\n' "$what"
    else
        printf 'FAIL %s\n' "$what"
        failed=1
    fi
}

# The needles the list holds, as package-check must get them.
tr -d '\r' <"$here/scripts/package-needles.txt" | grep -v -e '^#' -e '^$' >"$tmp/needles"
check "the shared list holds needles" [ -s "$tmp/needles" ]
# The source paths of the script extender's and its plugins' crates, as package-check must get them.
tr -d '\r' <"$here/scripts/package-program-needles.txt" | grep -v -e '^#' -e '^$' >"$tmp/paths"
check "the list of the programs' needles holds needles" [ -s "$tmp/paths" ]
# Their switches in the checkout REPO, as package-check must get them: none once the tables are gone.
switches_of() {
    cat "$1"/crates/host/data/extenders/*.tsv 2>/dev/null | tr -d '\r' | awk -F '\t' '!/^#/ && NF >= 3 { print $3 }' >"$tmp/switches"
}

# package-playtest.sh in the checkout REPO (its output in OUT), then the archive and the needles.
package() {
    repo=$1
    label=$2
    out=$tmp/out-$label
    mkdir -p -- "$out"
    rm -f -- "$recorded"
    switches_of "$repo"
    status=0
    # As made outside a GitHub run, also when this test is one: BUILD.txt then links the source in
    # the project's own repository (the release package below is made as by a run).
    (
        unset GITHUB_ACTIONS GITHUB_REPOSITORY GITHUB_RUN_ID
        sh "$repo/scripts/package-playtest.sh" --version selftest --system "$system" --test-build --use-built \
            --target "$tmp/target" --out "$out"
    ) >"$tmp/log" 2>&1 || status=$?
    cat "$tmp/log"
    name=nv-rs-preview-$system-test
    archive=$out/$name.tar.gz
    check "$label: package-playtest.sh ended with status 0 (was $status)" [ "$status" = 0 ]
    check "$label: it printed no write error (a pipe closed early)" sh -c '! grep -q "write error" "$1"' x "$tmp/log"
    check "$label: the archive is there" [ -s "$archive" ]
    check "$label: its checksum file is there" [ -s "$archive.sha256" ]
    if [ -s "$archive" ]; then
        tar -tzf "$archive" >"$tmp/entries"
        for file in play.sh nv-rs app/nv-viewer BUILD.txt LICENSE LEGAL.md THIRD-PARTY-NOTICES.txt "READ ME.txt"; do
            check "$label: the archive holds $file" grep -qxF -e "$name/$file" "$tmp/entries"
        done
        # Every notice of distribution/notices.txt under its own name.
        tab=$(printf '\t')
        tr -d '\r' <"$repo/distribution/notices.txt" | grep -v '^#' >"$tmp/notices"
        while IFS="$tab" read -r file named; do
            [ -n "$file" ] || continue
            check "$label: the archive holds licenses/$named (from $file)" grep -qxF -e "$name/licenses/$named" "$tmp/entries"
        done <"$tmp/notices"
        # And a crates.io crate's licence folder.
        first=$(cd -- "$repo/distribution/licenses" && git ls-files | sed -n 1p)
        check "$label: the archive holds licenses/$first" grep -qxF -e "$name/licenses/$first" "$tmp/entries"
        # A test build never sends crash reports: no crash service file in it.
        check "$label: the test build holds no crash-reports.txt" sh -c '! grep -qxF -e "$1" "$2"' x "$name/crash-reports.txt" "$tmp/entries"
        tar -xzf "$archive" -C "$tmp" "$name/BUILD.txt"
        check "$label: BUILD.txt links the source in the project's repository" grep -qxF -e "Source: https://github.com/phase-1ne/mojave-ci/tree/$(git -C "$repo" rev-parse HEAD)" "$tmp/$name/BUILD.txt"
    fi
    if [ -f "$recorded" ]; then
        check "$label: package-check was not asked for a crash service file" sh -c '! grep -qxF -e --crash-reports "$1"' x "$recorded"
    fi
    # Every needle of the list after a --needle, byte for byte.
    if [ -f "$recorded" ]; then
        awk 'previous == "--needle" { print } { previous = $0 }' "$recorded" >"$tmp/given"
        while IFS= read -r needle; do
            check "$label: package-check got the needle $needle" grep -qxF -e "$needle" "$tmp/given"
        done <"$tmp/needles"
        # Every source path and every switch of a plugin after a --program-needle.
        awk 'previous == "--program-needle" { print } { previous = $0 }' "$recorded" >"$tmp/given"
        while IFS= read -r path; do
            check "$label: package-check got the plugin path $path for the programs" grep -qxF -e "$path" "$tmp/given"
        done <"$tmp/paths"
        while IFS= read -r switch; do
            check "$label: package-check got the plugin switch $switch for the programs" grep -qxF -e "$switch" "$tmp/given"
        done <"$tmp/switches"
    else
        check "$label: package-check was run" false
    fi
}

commit_in_clone() { # MESSAGE: what the clone holds now, committed (the script refuses another checkout)
    git -C "$tmp/crlf" -c user.name=test -c user.email=test@example.invalid commit -q --allow-empty -m "$1 (test only)"
}
# A clone of this checkout whose two lists have CRLF line ends and no line end after the last
# needle, committed there (never pushed).
crlf_clone() {
    git clone -q -- "$here" "$tmp/crlf"
    awk '{ printf "%s%s", (NR > 1 ? "\r\n" : ""), $0 }' "$tmp/needles" >"$tmp/crlf/scripts/package-needles.txt"
    awk '{ printf "%s%s", (NR > 1 ? "\r\n" : ""), $0 }' "$tmp/paths" >"$tmp/crlf/scripts/package-program-needles.txt"
    git -C "$tmp/crlf" -c core.autocrlf=false add -- scripts/package-needles.txt scripts/package-program-needles.txt
    commit_in_clone "CRLF lists"
}
refused_in_clone() { # NAME, TEXT the refusal must hold: the clone as it is now gets no package
    status=0
    sh "$tmp/crlf/scripts/package-playtest.sh" --version selftest --system "$system" --test-build --use-built \
        --target "$tmp/target" --out "$tmp/out-$1" >"$tmp/log" 2>&1 || status=$?
    check "$1: package-playtest.sh refuses (status $status)" [ "$status" != 0 ]
    check "$1: it says why" grep -qF -e "$2" "$tmp/log"
    check "$1: it made no archive" sh -c '! ls "$1"/*.tar.gz >/dev/null 2>&1' x "$tmp/out-$1"
}

# The cases run as four chains side by side, each in a folder of its own under $tmp (its stand-ins,
# clones, archives and logs): the checkout's package; the CRLF clone's package and the plugins'
# tables; the needle lists' refusals; the release package. Their output is printed afterwards in
# this order.
chain_checkout() {
    package "$here" checkout
    # The Windows script, which this test cannot run, has to name the same repository.
    check "checkout: the Windows script links a package made outside a GitHub run to the project's repository" \
        grep -qF -e "else { 'phase-1ne/mojave-ci' }" "$here/scripts/package-playtest.ps1"
}

# The same from a clone whose two lists have CRLF line ends and no line end after the last needle.
chain_crlf() {
    crlf_clone
    for list in package-needles.txt package-program-needles.txt; do
        check "crlf: $list has CRLF line ends" grep -q "$(printf '\r')" "$tmp/crlf/scripts/$list"
        check "crlf: $list has no line end after its last needle" sh -c '[ "$(tail -c 1 "$1" | od -An -c | tr -d " ")" != "\n" ]' x "$tmp/crlf/scripts/$list"
    done
    package "$tmp/crlf" crlf
    # The plugins' tables go piece by piece when their code does. Without a row in them, and then
    # without them, the package is still made and the programs are still searched for the plugins'
    # source paths. A table that is there must be read, though: one that cannot be, or a row without
    # a name, stops the package. (No tables in this checkout: nothing to take away, and the runs
    # above were that case.)
    if ls "$tmp/crlf"/crates/host/data/extenders/*.tsv >/dev/null 2>&1; then
        for table in "$tmp/crlf"/crates/host/data/extenders/*.tsv; do
            grep '^#' "$table" >"$tmp/comments" || true
            cat "$tmp/comments" >"$table"
        done
        git -C "$tmp/crlf" add -- 'crates/host/data/extenders/*.tsv'
        commit_in_clone "Tables without a row"
        package "$tmp/crlf" no-rows
        check "no-rows: package-check got no switch for the programs" sh -c '! grep -q "^NV_" "$1"' x "$tmp/given"
        table=$(ls "$tmp/crlf"/crates/host/data/extenders/*.tsv | sed -n 1p)
        # A table that cannot be read. Not by its mode: git calls a file it cannot read changed, and
        # the script refuses such a checkout before it comes to the tables. So with an awk first on
        # PATH that fails on a table and is the real awk for everything else (left out where awk is
        # no file).
        awk=$(command -v awk)
        case $awk in
        /*)
            mkdir -- "$tmp/awk"
            printf '#!/bin/sh\nfor argument do\n    case $argument in\n    *crates/host/data/extenders/*.tsv) echo "awk: cannot open $argument" >&2; exit 2 ;;\n    esac\ndone\nexec "%s" "$@"\n' "$awk" >"$tmp/awk/awk"
            chmod 755 "$tmp/awk/awk"
            saved_path=$PATH
            PATH=$tmp/awk:$PATH
            refused_in_clone unread-table "cannot be read"
            PATH=$saved_path
            ;;
        esac
        printf 'a row\twith no name\t\tin its third column\n' >>"$table"
        git -C "$tmp/crlf" add -- 'crates/host/data/extenders/*.tsv'
        commit_in_clone "A row without a name, the only row"
        refused_in_clone nameless-row "no switch's name: a row without a third column"
        git -C "$tmp/crlf" rm -q -- 'crates/host/data/extenders/*.tsv'
        commit_in_clone "No tables of the plugins"
        package "$tmp/crlf" no-tables
        check "no-tables: package-check got no switch for the programs" sh -c '! grep -q "^NV_" "$1"' x "$tmp/given"
    fi
}

# And without the list's needles no package: that check of the programs must not go away unseen.
# From a CRLF clone of its own, without the plugins' tables as the chain above leaves them.
chain_lists() {
    crlf_clone
    if ls "$tmp/crlf"/crates/host/data/extenders/*.tsv >/dev/null 2>&1; then
        git -C "$tmp/crlf" rm -q -- 'crates/host/data/extenders/*.tsv'
        commit_in_clone "No tables of the plugins"
    fi
    printf '# no needle\n\n' >"$tmp/crlf/scripts/package-program-needles.txt"
    git -C "$tmp/crlf" add -- scripts/package-program-needles.txt
    commit_in_clone "A list without a needle"
    refused_in_clone empty-list "scripts/package-program-needles.txt lists no needle"
    git -C "$tmp/crlf" rm -q -- scripts/package-program-needles.txt
    commit_in_clone "No list"
    refused_in_clone no-list "scripts/package-program-needles.txt is missing"
}

chain_release() {
    # A release package made where the game is not (--game-check-later, as the package workflow
    # makes it), by this checkout's script on another checkout (--source): a clone whose origin is
    # a local copy with this commit as its main, so the script's "HEAD is on origin's main" holds
    # without the network. It is named and filled as a release package (crash-reports.txt in it,
    # package-check asked to compare it with the repository's) and BUILD.txt says the game check
    # comes later. Made as by a run of a fork, whose BUILD.txt links to that fork.
    git clone -q --bare -- "$here" "$tmp/origin.git"
    git -C "$tmp/origin.git" update-ref refs/heads/main "$(git -C "$here" rev-parse HEAD)"
    git -C "$tmp/origin.git" symbolic-ref HEAD refs/heads/main
    git clone -q -- "$tmp/origin.git" "$tmp/rel"
    out=$tmp/out-release
    mkdir -p -- "$out"
    rm -f -- "$recorded"
    status=0
    head=$(git -C "$here" rev-parse HEAD)
    GITHUB_ACTIONS=true GITHUB_SERVER_URL=https://github.com GITHUB_REPOSITORY=someone/nv-rs GITHUB_RUN_ID=4242 \
        GITHUB_REF=refs/heads/main GITHUB_SHA=$head \
        sh "$here/scripts/package-playtest.sh" --source "$tmp/rel" --version selftest --system "$system" --game-check-later \
        --use-built --target "$tmp/target" --out "$out" >"$tmp/log" 2>&1 || status=$?
    cat "$tmp/log"
    name=nv-rs-preview-$system
    archive=$out/$name.tar.gz
    check "release: package-playtest.sh ended with status 0 (was $status)" [ "$status" = 0 ]
    check "release: the archive has the release name" [ -s "$archive" ]
    check "release: its checksum file is there" [ -s "$archive.sha256" ]
    if [ -s "$archive" ]; then
        tar -tzf "$archive" >"$tmp/entries"
        check "release: the archive holds crash-reports.txt" grep -qxF -e "$name/crash-reports.txt" "$tmp/entries"
        tar -xzf "$archive" -C "$tmp" "$name/BUILD.txt" "$name/crash-reports.txt"
        check "release: its crash-reports.txt is the repository's" cmp -s "$tmp/rel/distribution/crash-reports.txt" "$tmp/$name/crash-reports.txt"
        check "release: BUILD.txt names the source commit" grep -qxF -e "Source commit: $head" "$tmp/$name/BUILD.txt"
        check "release: BUILD.txt links the source in the run's repository" grep -qxF -e "Source: https://github.com/someone/nv-rs/tree/$head" "$tmp/$name/BUILD.txt"
        check "release: BUILD.txt names the run in its repository" grep -qF -e "Built by GitHub Actions, run https://github.com/someone/nv-rs/actions/runs/4242, from refs/heads/main;" "$tmp/$name/BUILD.txt"
        check "release: BUILD.txt says the game check was not made where it was built" grep -q '^Checked against the game: not where it was built' "$tmp/$name/BUILD.txt"
        check "release: BUILD.txt says it is published only with its CHECKED.txt" grep -qF 'A release package: it is published only with that CHECKED.txt' "$tmp/$name/BUILD.txt"
    fi
    if [ -f "$recorded" ]; then
        check "release: package-check was asked to compare the crash service file" grep -qxF -e --crash-reports "$recorded"
        check "release: package-check was not given a game" sh -c '! grep -qxF -e --game "$1"' x "$recorded"
    else
        check "release: package-check was run" false
    fi
    # The refusals: a release package without the game and without --game-check-later, a package of
    # both kinds, and --game-check-later with a game.
    refused() { # NAME, TEXT the refusal must hold, then package-playtest.sh's arguments
        rwhat=$1
        rwant=$2
        shift 2
        status=0
        sh "$here/scripts/package-playtest.sh" --source "$tmp/rel" --version selftest --system "$system" --use-built \
            --target "$tmp/target" --out "$tmp/out-refused" "$@" >"$tmp/log" 2>&1 || status=$?
        check "refused: $rwhat (status $status)" [ "$status" != 0 ]
        check "refused: $rwhat says why" grep -qF -e "$rwant" "$tmp/log"
        check "refused: $rwhat made no archive" sh -c '! ls "$1"/*.tar.gz >/dev/null 2>&1' x "$tmp/out-refused"
    }
    refused "a release package without the game" "needs --game"
    refused "a package of both kinds" "give one of them" --game-check-later --test-build
    printf 'not the game\n' >"$tmp/FalloutNV.exe"
    refused "--game-check-later with a game" "with --game the check is made here" --game-check-later --game "$tmp/FalloutNV.exe"
}

chain() { # NAME: chain_NAME in the background, in $tmp/NAME, its output in $tmp/NAME.log
    mkdir -- "$tmp/$1"
    cp -- "$tmp/needles" "$tmp/paths" "$tmp/$1/"
    (
        tmp=$tmp/$1
        failed=0
        standins
        "chain_$1"
        : >"$tmp/ran"
        [ "$failed" = 0 ]
    ) >"$tmp/$1.log" 2>&1 &
    eval "pid_$1=\$!"
    pids="$pids $!"
}
for name in checkout crlf lists release; do chain "$name"; done
for name in checkout crlf lists release; do
    status=0
    eval "wait \$pid_$name" || status=$?
    cat -- "$tmp/$name.log"
    check "$name: its cases ran to their end" [ -f "$tmp/$name/ran" ]
    [ "$status" = 0 ] || failed=1
done
pids=''

# The real package-check refuses a file holding a Windows user folder in UTF-16 with these needles.
if [ -n "$checker" ]; then
    mkdir -p -- "$tmp/utf16"
    # (The backslash as \134: printf's \\ before an octal escape reads differently between shells.)
    printf 'x\000 \000C\000:\000\134\000U\000s\000e\000r\000s\000\134\000x\000' >"$tmp/utf16/notes.txt"
    set --
    while IFS= read -r needle; do set -- "$@" --needle "$needle"; done <"$tmp/needles"
    status=0
    "$checker" "$tmp/utf16" "$@" >"$tmp/real" 2>&1 || status=$?
    cat "$tmp/real"
    check "package-check refuses C:\Users\ in UTF-16 (status $status)" [ "$status" = 1 ]
    check "package-check names what it found" grep -q 'FOUND' "$tmp/real"
    # And a program holding a source path or a switch of the script extender or of one of its
    # plugins, whichever it is; the same program without one passes.
    switches_of "$here"
    cat "$tmp/paths" "$tmp/switches" >"$tmp/plugin-needles"
    set --
    while IFS= read -r needle; do set -- "$@" --program-needle "$needle"; done <"$tmp/plugin-needles"
    mkdir -p -- "$tmp/plain/app" "$tmp/built-in/app"
    printf '\177ELF a stand-in program, the game alone\n' >"$tmp/plain/app/nv-viewer"
    status=0
    "$checker" "$tmp/plain" "$@" >"$tmp/real" 2>&1 || status=$?
    check "package-check passes a program without a plugin's path or switch (status $status)" [ "$status" = 0 ]
    while IFS= read -r needle; do
        printf '\177ELF a stand-in program with %s in it\n' "$needle" >"$tmp/built-in/app/nv-viewer"
        status=0
        "$checker" "$tmp/built-in" "$@" >"$tmp/real" 2>&1 || status=$?
        check "package-check refuses a program holding $needle (status $status)" [ "$status" = 1 ]
        check "package-check names $needle" grep -qF -e "$needle" "$tmp/real"
    done <"$tmp/plugin-needles"
fi
[ "$failed" = 0 ] && echo "test-package-playtest.sh: passed" || echo "test-package-playtest.sh: FAILED"
[ "$failed" = 0 ]
