#!/bin/sh
# Tests scripts/check-format on a made-up workspace: each case but four (two where the script
# refuses, two without rustup) runs the script and cargo fmt --all -- --check, and both must pass
# or both fail, the script naming the file.
#
#   sh scripts/test-check-format.sh
#
# Needs git, python3, cargo and rustfmt (the compiler of rust-toolchain.toml); nothing is built.
# CI runs it (.github/workflows/rust.yml).
set -eu
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
# shellcheck disable=SC2046
unset $(git rev-parse --local-env-vars)

here=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
repo=$tmp/repo
# Badly formatted, for a file that has to be formatted to pass.
bad='fn   badly( ) {   }'

passed=0
failed=0
ok() {
    passed=$((passed + 1))
    printf 'ok   %s\n' "$1"
}
fail() {
    failed=$((failed + 1))
    printf 'FAIL %s\n' "$@"
}

# A workspace of two crates: a (a library with a test, a module folder, a #[path] module and an
# include!d file) and b (a binary).
fresh() {
    rm -rf -- "$repo"
    mkdir -p "$repo/a/src/m" "$repo/a/tests" "$repo/b/src" "$repo/shared"
    cp -- "$here/rust-toolchain.toml" "$repo/"
    printf '[workspace]\nresolver = "2"\nmembers = ["a", "b"]\n' >"$repo/Cargo.toml"
    printf '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2021"\n' >"$repo/a/Cargo.toml"
    printf '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2021"\n' >"$repo/b/Cargo.toml"
    cat >"$repo/a/src/lib.rs" <<'EOF'
#[path = "../../shared/elsewhere.rs"]
mod elsewhere;
mod m;

pub const TABLE: [u8; 2] = include!("table.in");
EOF
    printf '[1, 2]\n' >"$repo/a/src/table.in"
    printf 'mod leaf;\n' >"$repo/a/src/m/mod.rs"
    printf 'pub fn leaf() {}\n' >"$repo/a/src/m/leaf.rs"
    printf 'mod beside;\n' >"$repo/shared/elsewhere.rs"
    printf 'pub fn beside() {}\n' >"$repo/shared/beside.rs"
    printf '#[test]\nfn works() {}\n' >"$repo/a/tests/works.rs"
    printf 'fn main() {}\n' >"$repo/b/src/main.rs"
    git -C "$repo" init -q
    git -C "$repo" add -A
}

# case NAME STATUS TEXT: the script ends with STATUS (0 or 1) and prints TEXT, and cargo fmt
# ends the same way. With --refuses, the script ends with 1 and cargo fmt is not asked.
case_() {
    refuses=
    if [ "$1" = --refuses ]; then refuses=1; shift; fi
    status=0
    out=$(cd -- "$repo" && python3 "$here/scripts/check-format" 2>&1) || status=$?
    if [ "$status" != "$2" ] || ! printf '%s\n' "$out" | grep -qF -- "$3"; then
        fail "$1: status $status, wanted $2 with \"$3\"" "$out"
        return
    fi
    if [ -z "$refuses" ]; then
        cargo=0
        (cd -- "$repo" && cargo fmt --all -- --check >/dev/null 2>&1) || cargo=$?
        [ "$cargo" != 0 ] && cargo=1
        if [ "$cargo" != "$2" ]; then
            fail "$1: cargo fmt ends with $cargo, the script with $2"
            return
        fi
    fi
    ok "$1"
}

fresh
case_ 'a formatted workspace passes' 0 'targets formatted'

fresh
printf '%s\n' "$bad" >>"$repo/a/src/m/leaf.rs"
case_ 'a file that declares no module is checked' 1 'a/src/m/leaf.rs'

fresh
printf '%s\n' "$bad" >>"$repo/a/src/m/mod.rs"
case_ 'a file that declares modules is checked' 1 'a/src/m/mod.rs'

fresh
printf '%s\n' "$bad" >>"$repo/b/src/main.rs"
case_ "a binary's root is checked" 1 'b/src/main.rs'

fresh
printf '%s\n' "$bad" >>"$repo/a/tests/works.rs"
case_ "a test's root is checked" 1 'a/tests/works.rs'

fresh
printf '%s\n' "$bad" >>"$repo/shared/elsewhere.rs"
case_ 'a #[path] file out of the crates is checked' 1 'shared/elsewhere.rs'

fresh
printf '%s\n' "$bad" >>"$repo/shared/beside.rs"
case_ "a #[path] file's own module, beside it, is checked" 1 'shared/beside.rs'

fresh
printf 'mod gone;\n' >>"$repo/a/src/m/mod.rs"
case_ 'a module without its file fails' 1 'gone'

fresh
mkdir -p "$repo/a/src/m/leaf"
printf 'pub fn two() {}\n' >"$repo/a/src/m/leaf/mod.rs"
case_ 'a module with two files fails' 1 'leaf'

fresh
printf '#[rustfmt::skip]\nmod kept;\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
mkdir -p "$repo/a/src/m/kept"
printf 'mod under;\n%s\n' "$bad" >"$repo/a/src/m/kept.rs"
printf '%s\n' "$bad" >"$repo/a/src/m/kept/under.rs"
case_ 'a #[rustfmt::skip] module and the modules under it are not checked' 0 'targets formatted'

fresh
printf '%s\n' "$bad" >"$repo/a/src/table.in"
printf '%s\n' "$bad" >"$repo/a/src/orphan.rs"
case_ 'an include!d file and a file no module reaches are not checked' 0 'targets formatted'

fresh
printf '// include!("m/leaf.rs")\n' >>"$repo/a/src/lib.rs"
printf '%s\n' "$bad" >>"$repo/a/src/m/leaf.rs"
case_ 'include! in a comment leaves the module checked' 1 'a/src/m/leaf.rs'

fresh
printf '// #[rustfmt::skip]\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
printf '%s\n' "$bad" >>"$repo/a/src/m/leaf.rs"
case_ 'a #[rustfmt::skip] in a comment does not skip the module' 1 'a/src/m/leaf.rs'

fresh
printf '#[path = "other.rs"] // the other one\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
printf '%s\n' "$bad" >"$repo/a/src/m/other.rs"
case_ 'a #[path] with a comment after it is followed' 1 'a/src/m/other.rs'

fresh
printf '#[path = "other.rs"]\n\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
printf '%s\n' "$bad" >"$repo/a/src/m/other.rs"
case_ 'a #[path] above a blank line is followed' 1 'a/src/m/other.rs'

fresh
printf '#[cfg_attr(\n    unix,\n    allow(dead_code)\n)]\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
printf '%s\n' "$bad" >>"$repo/a/src/m/leaf.rs"
case_ 'a module below an attribute over several lines is checked' 1 'a/src/m/leaf.rs'

fresh
printf '#[path = r"other.rs"]\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
printf '%s\n' "$bad" >"$repo/a/src/m/other.rs"
case_ 'a #[path] in a raw string is followed' 1 'a/src/m/other.rs'

fresh
printf '#[path = "gone/../leaf.rs"]\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
case_ 'a #[path] through a missing folder fails' 1 'leaf'

fresh
printf 'mod z;\n' >"$repo/a/src/m/mod.rs"
printf 'pub fn z() {}\n' >"$repo/a/src/m/z.rs"
printf 'mod \340\244\250\340\244\256\340\244\270\340\245\215\340\244\244\340\245\207;\n' >>"$repo/a/src/m/mod.rs"
printf '%s\n' "$bad" >"$repo/a/src/m/$(printf '\340\244\250\340\244\256\340\244\270\340\245\215\340\244\244\340\245\207').rs"
case_ 'a module with a name in another script is checked' 1 '.rs'

fresh
printf '#[cfg_attr(\n    unix,\n    allow(dead_code)\n)] // a comment\n#[path = "other.rs"]\nmod leaf;\n' >"$repo/a/src/m/mod.rs"
printf '%s\n' "$bad" >"$repo/a/src/m/other.rs"
case_ 'a #[path] below an attribute over several lines with a comment is followed' 1 'a/src/m/other.rs'


fresh
mkdir -p "$repo/a/src/inner"
printf 'mod inner {\n    mod deep;\n}\n' >>"$repo/a/src/lib.rs"
printf '%s\n' "$bad" >"$repo/a/src/inner/deep.rs"
case_ 'a module in an inline module is checked' 1 'a/src/inner/deep.rs'

fresh
printf 'max_width = 20\n' >"$repo/a/rustfmt.toml"
case_ "a crate's own rustfmt.toml is read" 1 'a/src'

# Editions: cargo fmt takes each target's own, and for a root file that two targets share, the
# first one's (packages in cargo metadata's order: a before b). gen is a keyword from 2024 on.
fresh
printf 'pub fn gen() {}\n' >"$repo/b/src/lib.rs"
printf '\n[lib]\nedition = "2024"\n' >>"$repo/b/Cargo.toml"
case_ "a target's own edition is the one checked" 1 'b/src/lib.rs'

fresh
sed -i 's/edition = "2021"/edition = "2024"/' "$repo/b/Cargo.toml"
printf 'pub fn gen() {}\n' >"$repo/b/src/lib.rs"
printf '\n[lib]\nedition = "2021"\n' >>"$repo/b/Cargo.toml"
case_ "a target's own edition is the one checked, the other way" 0 'targets formatted'

for alias in '../a/src/lib.rs' '../a/src/../src/lib.rs'; do
    fresh
    sed -i 's/edition = "2021"/edition = "2024"/' "$repo/a/Cargo.toml"
    printf 'pub fn gen() {}\n' >>"$repo/a/src/lib.rs"
    printf '\n[lib]\npath = "%s"\n' "$alias" >>"$repo/b/Cargo.toml"
    case_ "a root file two targets share takes the first one's edition ($alias)" 1 'a/src/lib.rs'
done

fresh
status=0
(cd -- "$repo" && RUSTFMT=/bin/false python3 "$here/scripts/check-format" >/dev/null 2>&1) || status=$?
cargo=0
(cd -- "$repo" && RUSTFMT=/bin/false cargo fmt --all -- --check >/dev/null 2>&1) || cargo=$?
if [ "$status" = 1 ] && [ "$cargo" != 0 ]; then ok 'RUSTFMT is the rustfmt run'; else fail "RUSTFMT: script $status, cargo fmt $cargo"; fi

fresh
printf 'not toml [\n' >>"$repo/a/Cargo.toml"
case_ --refuses "a broken Cargo.toml stops it with cargo's message" 1 'Cargo.toml'

fresh
ln -s nowhere.rs "$repo/a/src/m/gone.rs"
case_ 'a link to nothing beside the modules changes nothing' 0 'targets formatted'

fresh
# Outside the workspace's folder: inside it, a path dependency is a member like the others.
mkdir -p "$tmp/outside/src"
printf '[package]\nname = "c"\nversion = "0.1.0"\nedition = "2021"\n' >"$tmp/outside/Cargo.toml"
printf 'pub fn c() {}\n' >"$tmp/outside/src/lib.rs"
printf '\n[dependencies]\nc = { path = "../../outside" }\n' >>"$repo/a/Cargo.toml"
case_ --refuses 'a path dependency outside the workspace is refused' 1 'Path dependencies outside the workspace'

# A PATH without rustup, as with a distribution's Rust: first with rustfmt, then without.
unset RUSTFMT
mkdir "$tmp/bin"
for tool in python3 git cargo rustc rustfmt; do
    ln -s "$(command -v "$tool")" "$tmp/bin/$tool"
done
fresh
status=0
out=$(cd -- "$repo" && PATH=$tmp/bin python3 "$here/scripts/check-format" 2>&1) || status=$?
if [ "$status" = 0 ]; then ok 'without rustup, the rustfmt on PATH runs'; else fail "without rustup: status $status" "$out"; fi
rm "$tmp/bin/rustfmt"
status=0
out=$(cd -- "$repo" && PATH=$tmp/bin python3 "$here/scripts/check-format" 2>&1) || status=$?
if [ "$status" = 1 ] && [ "$out" = 'rustfmt not found: install it or set RUSTFMT' ]; then
    ok 'without rustup and rustfmt it says so'
else
    fail "without rustup and rustfmt: status $status" "$out"
fi

printf '%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" = 0 ]
