#!/bin/sh
# Tests scripts/package-licences.sh (the licence checks of the Linux and macOS packages) on a
# made-up repository: cargo tree's list read the way the packages read it (its "(*)" and
# "(proc-macro)" marks), and each check failing on what it is for.
#
#   SH=dash sh scripts/test-package-licences.sh     (SH: the shell that runs the checks; default sh)
#
# Needs git and a POSIX shell; no Rust build. CI runs it on Linux with the runner's sh
# (.github/workflows/check.yml).
set -eu
SH=${SH:-sh}

script=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)/package-licences.sh
[ -f "$script" ] || { echo "test-package-licences.sh: no $script" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
repo=$(CDPATH='' cd -- "$tmp" && pwd -P)/repo
mkdir -p -- "$repo"

passed=0
failed=0
ok() {
    passed=$((passed + 1))
    printf 'ok   %s\n' "$1"
}
bad() {
    failed=$((failed + 1))
    printf 'FAIL %s\n' "$1"
}

# The made-up repository: two crates.io crates (one a macro crate), the program's own crates (one a
# macro crate), a vendored crate, and another crate's LICENSE that is not the program's.
make_repo() {
    rm -rf -- "$repo"
    mkdir -p -- "$repo/distribution/licenses/a-1.0" "$repo/distribution/licenses/b-2.0" \
        "$repo/distribution/licenses/c-0.38.0+1.3.281" "$repo/app" "$repo/crates/own" "$repo/crates/pm" "$repo/crates/other" "$repo/vendor/v"
    printf 'MIT\n' >"$repo/distribution/licenses/a-1.0/LICENSE-MIT"
    printf 'MIT\n' >"$repo/distribution/licenses/b-2.0/LICENSE-MIT"
    printf 'MIT\n' >"$repo/distribution/licenses/c-0.38.0+1.3.281/LICENSE-MIT"
    printf 'own notice\n' >"$repo/crates/own/NOTICE"
    printf 'vendored\n' >"$repo/vendor/v/LICENSE.MIT"
    printf 'not the program\n' >"$repo/crates/other/LICENSE"
    cat >"$repo/Cargo.lock" <<'EOF'
version = 4

[[package]]
name = "a"
version = "1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00"

[[package]]
name = "app"
version = "0.1.0"
dependencies = [
 "a",
]

[[package]]
name = "b"
version = "2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00"

[[package]]
name = "c"
version = "0.38.0+1.3.281"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00"
EOF
    printf 'NOTICES\n\na 1.0\n  License expression: MIT\n\nb 2.0\n  License expression: MIT\n\nc 0.38.0+1.3.281\n' \
        >"$repo/distribution/THIRD-PARTY-NOTICES.txt"
    printf '# the notices\ncrates/own/NOTICE\tNOTICE-own\r\nvendor/v/LICENSE.MIT\tLICENSE-v.MIT\n' \
        >"$repo/distribution/notices.txt"
    cat >"$repo/crates.txt" <<EOF
app v0.1.0 ($repo/app)
a v1.0
own v0.1.0 ($repo/crates/own)
b v2.0 (proc-macro)
c v0.38.0+1.3.281
b v2.0 (proc-macro) (*)
a v1.0 (*)
own v0.1.0 ($repo/crates/own) (*)
pm v0.1.0 ($repo/crates/pm) (proc-macro)
v v30.0.1 ($repo/vendor/v)
EOF
    git -C "$repo" init -q
    git -C "$repo" -c core.autocrlf=false -c core.safecrlf=false add -A
}

# Runs the checks in the repository: status and stderr.
run() {
    status=0
    (cd -- "$repo" && $SH "$script" crates.txt) >"$tmp/out" 2>"$tmp/err" || status=$?
}

expect_fail() { # NAME TEXT: the checks fail, naming TEXT
    run
    if [ "$status" = 1 ] && grep -qF -e "$2" "$tmp/err"; then
        ok "$1"
    else
        bad "$1 (status $status; stderr: $(cat "$tmp/err"))"
    fi
}

# The two lists, read from cargo tree's lines.
make_repo
got=$(cd -- "$repo" && $SH "$script" --crates crates.txt | tr '\n' ' ')
want="a-1.0 b-2.0 c-0.38.0+1.3.281 "
[ "$got" = "$want" ] && ok "crates.io crates: $want(marks, \"(proc-macro) (*)\" too, taken off; build metadata kept)" ||
    bad "crates.io crates: got '$got', want '$want'"
got=$(cd -- "$repo" && $SH "$script" --folders crates.txt | tr '\n' ' ')
want="$repo/app $repo/crates/own $repo/crates/pm $repo/vendor/v "
[ "$got" = "$want" ] && ok "path crates' folders: app, crates/own, crates/pm, vendor/v (no \"*\", no \"proc-macro\")" ||
    bad "path crates' folders: got '$got', want '$want'"

# Complete: passes, says nothing (crates/other/LICENSE is not the program's, so not asked for: a
# "*" taken for a folder would ask for it).
make_repo
run
if [ "$status" = 0 ] && [ ! -s "$tmp/err" ]; then ok "complete licences pass"; else bad "complete licences: status $status; $(cat "$tmp/err")"; fi

make_repo
rm -rf -- "$repo/distribution/licenses/b-2.0"
expect_fail "a crates.io crate's licence folder removed fails" "no licence folder in distribution/licenses for: b-2.0"

make_repo
printf 'vendor/v/LICENSE.MIT\tLICENSE-v.MIT\n' >"$repo/distribution/notices.txt"
expect_fail "a path crate's NOTICE not in notices.txt fails" "not in distribution/notices.txt (add them there and to LEGAL.md): crates/own/NOTICE"

make_repo
printf 'NOTICES\n\na 1.0\n' >"$repo/distribution/THIRD-PARTY-NOTICES.txt"
expect_fail "a Cargo.lock package without its THIRD-PARTY-NOTICES.txt entry fails" "THIRD-PARTY-NOTICES.txt has no entry for: b 2.0"

make_repo
cat >>"$repo/Cargo.lock" <<'EOF'

[[package]]
name = "g"
version = "0.3.0"
source = "git+https://example.invalid/g?rev=1#0123"
EOF
printf 'g 0.3.0\n' >>"$repo/distribution/THIRD-PARTY-NOTICES.txt"
expect_fail "a crate from Git in Cargo.lock fails" "not from crates.io (from Git or another source)"

make_repo
printf 'far v0.1.0 (%s/elsewhere/far)\n' "$tmp" >>"$repo/crates.txt"
expect_fail "a path crate outside the repository fails" "path crates outside the repository"

# script-extender's own lock file is held to the same rules.
second_lock() { # NAME VERSION SOURCE
    mkdir -p -- "$repo/script-extender"
    printf 'version = 4\n\n[[package]]\nname = "a"\nversion = "1.0"\nsource = "registry+x"\n\n[[package]]\nname = "%s"\nversion = "%s"\nsource = "%s"\n' \
        "$1" "$2" "$3" >"$repo/script-extender/Cargo.lock"
}
make_repo
second_lock s 3.0 registry+x
expect_fail "a package of script-extender/Cargo.lock without its entry fails" "THIRD-PARTY-NOTICES.txt has no entry for: s 3.0"
printf '\ns 3.0\n' >>"$repo/distribution/THIRD-PARTY-NOTICES.txt"
run
if [ "$status" = 0 ] && [ ! -s "$tmp/err" ]; then ok "and passes with it"; else bad "with its entry: status $status; $(cat "$tmp/err")"; fi
second_lock s 3.0 git+x
expect_fail "a crate from Git in script-extender/Cargo.lock fails" "not from crates.io (from Git or another source)"

for extender in nvse jip johnnyguitar uio; do
    make_repo
    printf '%s v0.1.0 (%s/crates/%s)\n' "$extender" "$repo" "$extender" >>"$repo/crates.txt"
    mkdir -p -- "$repo/crates/$extender"
    expect_fail "a program built with $extender fails" "a package is the game alone: $extender "
done
# Another name hides none of them: a crate in an extender's folder is refused under any name.
for extender in nvse jip johnnyguitar uio; do
    make_repo
    printf 'renamed-%s v0.1.0 (%s/crates/%s) (*)\n' "$extender" "$repo" "$extender" >>"$repo/crates.txt"
    mkdir -p -- "$repo/crates/$extender"
    expect_fail "a crate in the folder of $extender under another name fails" "a package is the game alone: renamed-$extender "
done
# Nor does another folder: a crate with an extender's name is refused wherever it lies.
for extender in nvse jip johnnyguitar uio; do
    make_repo
    printf '%s v0.1.0 (%s/crates/moved)\n' "$extender" "$repo" >>"$repo/crates.txt"
    mkdir -p -- "$repo/crates/moved"
    expect_fail "a crate named $extender in another folder fails" "a package is the game alone: $extender "
done
# A crate split off one of them: below its folder, or with a name or a folder that starts with its
# name and "-" or "_".
for extender in nvse jip johnnyguitar uio; do
    make_repo
    printf 'inner v0.1.0 (%s/crates/%s/core)\n' "$repo" "$extender" >>"$repo/crates.txt"
    mkdir -p -- "$repo/crates/$extender/core"
    expect_fail "a crate below the folder of $extender fails" "a package is the game alone: inner "
    make_repo
    printf '%s-core v0.1.0 (%s/crates/own)\n' "$extender" "$repo" >>"$repo/crates.txt"
    mkdir -p -- "$repo/crates/own"
    expect_fail "a path crate named $extender-core fails" "a package is the game alone: $extender-core "
    make_repo
    printf 'own v0.1.0 (%s/crates/%s_macros) (proc-macro)\n' "$repo" "$extender" >>"$repo/crates.txt"
    mkdir -p -- "$repo/crates/${extender}_macros"
    expect_fail "a crate in the folder ${extender}_macros fails" "a package is the game alone: own "
done
# No extender: a crates.io crate whose name starts like one, and path crates whose name or folder
# only holds an extender's letters; nor the crate of the Linux package's app/nv-viewer-se.
make_repo
printf 'uio-sys v1.0\nnvsetools v0.1.0 (%s/crates/own)\njipper v0.1.0 (%s/crates/jipper)\nfluid v0.1.0 (%s/crates/studio)\nscript-extender v0.1.0 (%s/script-extender)\n' "$repo" "$repo" "$repo" "$repo" >>"$repo/crates.txt"
mkdir -p -- "$repo/distribution/licenses/uio-sys-1.0" "$repo/crates/own" "$repo/crates/jipper" "$repo/crates/studio" "$repo/script-extender"
run
if [ "$status" = 0 ] && [ ! -s "$tmp/err" ]; then ok "crates named like an extender pass"; else bad "crates named like an extender: status $status; $(cat "$tmp/err")"; fi
# Nor is the repository's own path part of a crate's folder: a checkout below folders named like
# extenders (one with a space in its name) passes as it is.
usual=$repo
repo="${usual%/repo}/jip/nvse_work/my repo"
make_repo
run
if [ "$status" = 0 ] && [ ! -s "$tmp/err" ]; then ok "a repository below folders named like extenders passes"; else bad "a repository below folders named like extenders: status $status; $(cat "$tmp/err")"; fi
repo=$usual
# Upper case hides none of them, in a name or in a folder.
make_repo
printf 'NVSE-Core v0.1.0 (%s/crates/own)\n' "$repo" >>"$repo/crates.txt"
expect_fail "a path crate named NVSE-Core fails" "a package is the game alone: NVSE-Core "
make_repo
printf 'shout v0.1.0 (%s/crates/JIP)\n' "$repo" >>"$repo/crates.txt"
mkdir -p -- "$repo/crates/JIP"
expect_fail "a crate in the folder JIP fails" "a package is the game alone: shout "

make_repo
: >"$repo/crates.txt"
expect_fail "an empty list of crates fails" "the list of the program's crates is empty or missing"

make_repo
printf 'version = 4\n' >"$repo/Cargo.lock"
expect_fail "a Cargo.lock with no crates.io package fails" "no crates.io package read from Cargo.lock"

make_repo
rm -f -- "$repo/distribution/notices.txt"
expect_fail "a missing notices.txt fails" "distribution/notices.txt is missing"

make_repo
rm -rf -- "$repo/distribution/licenses/c-0.38.0+1.3.281"
expect_fail "a build-metadata crate's licence folder removed fails" "no licence folder in distribution/licenses for: c-0.38.0+1.3.281"

printf 'test-package-licences.sh: %s passed, %s failed\n' "$passed" "$failed"
[ "$failed" = 0 ]
