#!/bin/sh
# Tests what holds a change of the engine to the comparisons with the original program, on a
# made-up repository: the last part of scripts/check, and research/original-check/run.py with
# stand-ins for cargo and nv-pure. Also the check of Cargo.lock's hash in scripts/check.
#
#   sh scripts/test-check.sh
#
# Needs git, python3 and a POSIX shell; no Rust build and no game. CI runs it
# (.github/workflows/check.yml).
set -eu
# The made-up commits must not depend on the user's git settings, such as signing.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
# Nor may they reach a repository that git was pointed at from outside, as in a hook: they
# commit and reset.
# shellcheck disable=SC2046
unset $(git rev-parse --local-env-vars)

here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)
[ -f "$here/check" ] || { echo "test-check.sh: no $here/check" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
repo=$tmp/repo
record=research/original-check/record.tsv
gates='pure-translated pure-default pure-translated-24bit pure-default-24bit'
tab=$(printf '\t')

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
# that NAME A OPERATOR B: the shell test holds.
that() {
    if [ "$2" "$3" "$4" ]; then ok "$1"; else fail "$1: not $2 $3 $4"; fi
}
# expect STATUS TEXT NAME [BASE]: scripts/check BASE (default: the commit before HEAD) ends with
# STATUS and prints TEXT.
expect() {
    status=0
    out=$(cd -- "$repo" && python3 scripts/check "${4:-HEAD^}" 2>&1) || status=$?
    if [ "$status" = "$1" ] && printf '%s\n' "$out" | grep -qF -- "$2"; then
        ok "$3"
    else
        fail "$3: status $status, wanted $1 with \"$2\"" "$out"
    fi
}
# The name of the engine or the program, as the files are in the working tree.
name() {
    (cd -- "$repo" && python3 scripts/check --game-code) | sed -n "s/^$1 //p"
}
commit() {
    git -C "$repo" add -A
    git -C "$repo" commit -q -m "$1"
}
back() {
    git -C "$repo" reset -q --hard "${1:-HEAD^}"
}
more() {
    for file; do printf 'fn more() {}\n' >>"$repo/$file"; done
}
# in_name SCOPE YES|NO NAME FILE...: a change of each file changes the scope's name, or not.
in_name() {
    scope=$1 want=$2 title=$3
    shift 3
    for file; do
        before=$(name "$scope")
        more "$file"
        if [ "$before" = "$(name "$scope")" ]; then now=no; else now=yes; fi
        git -C "$repo" checkout -q -- "$file"
        [ "$now" = "$want" ] || { fail "$title: $file"; return; }
    done
    ok "$title"
}
# Writes the record as run.py does, for the files as they are.
record_now() {
    {
        printf '# a comment\n'
        for gate in $gates; do
            printf '%s\tengine\tgate\t%s\t2026-01-01\tresult\n' "$gate" "$(name engine)"
        done
        printf 'route\tprogram\t-\t%s\t2026-01-01\tresult\n' "$(name program)"
    } >"$repo/$record"
}

engine=$repo/crates/engine
mkdir -p -- "$engine/src/part" "$engine/src/tests" "$engine/tests" "$engine/data" "$repo/crates/engine-core/src" \
    "$repo/crates/host/src" "$repo/crates/nvinspect/src" "$repo/viewer/src" "$repo/vendor/dep/src" \
    "$repo/distribution" "$repo/scripts" "$repo/research/nv-oracle/nv-pure" "$repo/research/nv-oracle/nv-call" \
    "$repo/research/original-check"
git -C "$repo" init -q
git -C "$repo" config user.name test
git -C "$repo" config user.email test@example.invalid
cp -- "$here/check" "$repo/scripts/check"
cp -- "$here/../research/original-check/run.py" "$repo/research/original-check/run.py"
printf '[workspace]\n' >"$repo/Cargo.toml"
printf '# lock\n' >"$repo/Cargo.lock"
lock_hash=distribution/DEPENDENCY-LOCK.sha256
hash=718475cd179c5fce5f3cbaf68fb45b15017015ebeec359c040cf704e3f1c86b6
printf '%s\n' "$hash" >"$repo/$lock_hash"
printf 'ignored/\n' >"$repo/.gitignore"
# Built only for tests: tests.rs with its helper.rs, and checks_tests.rs. Declared for tests and
# also built another way: part/tests.rs, both.rs, one_line.rs, attribute.rs and included.rs.
cat >"$engine/src/lib.rs" <<'EOF'
mod part;
#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "checks_tests.rs"]
mod checks;
#[cfg(test)]
mod both;
#[cfg(test)]
mod one_line;
#[cfg(not(test))] mod one_line;
#[cfg(test)]
mod attribute;
#[cfg_attr(not(test), path = "attribute.rs")] mod attribute_too;
#[cfg(test)]
mod included;
include!("included.rs");
pub static DATA: &str = include_str!("../data/table.tsv");
pub fn f() -> u32 { 1 }
EOF
printf 'mod tests;\n#[path = "../both.rs"]\nmod both;\npub fn g() {}\n' >"$engine/src/part/mod.rs"
printf 'mod helper;\nfn t() {}\n' >"$engine/src/tests.rs"
for file in src/tests/helper.rs src/part/tests.rs src/checks_tests.rs src/both.rs src/one_line.rs \
    src/attribute.rs src/included.rs tests/it.rs; do
    printf 'fn t() {}\n' >"$engine/$file"
done
printf 'text\n' >"$engine/README.md"
printf 'a\tb\n' >"$engine/data/table.tsv"
for file in crates/engine-core/src/lib.rs crates/host/src/lib.rs vendor/dep/src/lib.rs \
    research/nv-oracle/nv-call/main.rs; do
    printf 'pub fn h() {}\n' >"$repo/$file"
done
printf 'fn main() {}\n' >"$repo/crates/nvinspect/src/main.rs"
printf 'fn main() {}\n' >"$repo/viewer/src/main.rs"
printf 'icon\n' >"$repo/viewer/mci.ico"
printf '[General]\n' >"$repo/distribution/mojave-ci-sections.ini"
printf 'text\n' >"$repo/distribution/notices.txt"
printf 'address\tunit\n00000001\ta\n00000002\tb\n00000003\tc\n' >"$repo/research/nv-oracle/nv-pure/pure.tsv"
commit start
record_now
commit record

# scripts/check: a change of the engine needs the record to name it.
expect 0 'compared with the original, as recorded' 'a record of the files of HEAD passes'
printf 'raise SystemExit("not Python%ss own hashlib")\n' "'" >"$repo/scripts/hashlib.py"
expect 0 'compared with the original, as recorded' 'a file beside scripts/check does not stand in for a module of Python'
rm -- "$repo/scripts/hashlib.py"

first=$(name engine)
printf 'pub fn f2() -> u32 { 2 }\n' >>"$engine/src/lib.rs"
changed=$(name engine)
that 'an uncommitted change gives the engine another name' "$changed" != "$first"
(cd -- "$repo" && python3 scripts/check --game-code engine | :) 2>"$tmp/early"
that 'a reader of the list of files that stops early is no error' "$(wc -c <"$tmp/early")" -eq 0
printf 'pub fn n() {}\n' >"$engine/src/new.rs"
that 'so does a file that is not yet tracked' "$(name engine)" != "$changed"
rm -- "$engine/src/new.rs"
mkdir -- "$engine/ignored"
printf 'pub fn n() {}\n' >"$engine/ignored/new.rs"
that 'an ignored file does not' "$(name engine)" = "$changed"
commit 'change the engine'
that 'a commit has the name its files had before it' "$(name engine)" = "$changed"
expect 1 'Rerun the comparisons with the original' 'a change of the engine without the comparisons fails'
expect 1 'pure-default, pure-default-24bit, pure-translated, pure-translated-24bit in' \
    'the failure names the comparisons that are behind'
record_now
expect 1 'Rerun the comparisons with the original' 'a record that is not committed does not count'
git -C "$repo" checkout -q -- "$record"

printf 'text\n' >"$repo/notes.txt"
commit 'something else'
expect 0 'not changed by these commits' 'commits that leave the engine alone pass on a record that is behind'
expect 1 'Rerun the comparisons with the original' 'an unknown base checks the record itself' no-such-commit
sed "s/${tab}gate${tab}[0-9a-f]*${tab}/${tab}gate${tab}deadbeefdeadbeef${tab}/" "$repo/$record" >"$tmp/record"
cp -- "$tmp/record" "$repo/$record"
commit 'a record of no run'
expect 1 'these commits write the line of pure-default' 'commits that write a line of the record for other files fail'
back
sed "s/^\(pure-default${tab}.*\)result$/\1better/" "$repo/$record" >"$tmp/record"
cp -- "$tmp/record" "$repo/$record"
commit 'another result'
expect 1 'these commits write the line of pure-default,' 'also when they only reword what it showed'
back
printf '# more\n' >>"$repo/scripts/check"
commit 'change the check'
expect 1 'these commits change scripts/check' 'commits that change scripts/check do not pass on a record that is behind'
back

record_now
commit 'rerun'
expect 0 'compared with the original, as recorded' 'the rerun record passes' HEAD~3
printf '# more\n' >>"$repo/scripts/check"
commit 'change the check'
expect 0 'compared with the original, as recorded' 'and pass on a record of the files of HEAD'
back

# The hash of Cargo.lock beside the packages' notices: of the file without its carriage returns.
rm -- "$repo/$lock_hash"
commit 'no hash of the lock file'
expect 1 "$lock_hash does not hold its hash" 'a commit without the hash of Cargo.lock fails'
back
expect 0 "$lock_hash holds the hash of Cargo.lock" 'the hash of Cargo.lock passes'
printf '%s\n' "0$hash" >"$repo/$lock_hash"
commit 'another hash'
expect 1 "$lock_hash does not hold its hash" 'another hash than that of Cargo.lock fails'
expect 1 "then put $hash in $lock_hash" 'and the error names the hash to put there'
printf '%s\n' "$hash" >"$repo/$lock_hash"
expect 1 "$lock_hash does not hold its hash" 'a hash that is not committed does not count'
back
# The whitespace check objects to the carriage returns themselves, so only the line counts here.
printf '# lock\r\r\n' >"$repo/Cargo.lock"
commit 'a lock file with carriage returns'
out=$(cd -- "$repo" && python3 scripts/check 'HEAD^' 2>&1) || :
case $out in
*"$lock_hash holds the hash of Cargo.lock"*) ok 'carriage returns in Cargo.lock leave its hash as it is' ;;
*) fail 'carriage returns in Cargo.lock change its hash' "$out" ;;
esac
back

# What is in which name.
printf 'table.tsv' >"$engine/data/other"
as_file=$(name engine)
rm -- "$engine/data/other"
ln -s table.tsv "$engine/data/other"
that 'a link is not the file that holds its text' "$(name engine)" != "$as_file"
record_now
commit 'a link'
expect 0 'compared with the original, as recorded' 'a commit names a link as the working tree does'
back
in_name engine yes 'the engine is its crates with what they include, the vendored crates, the lock file and the tools of the comparison' \
    crates/engine/src/lib.rs crates/engine-core/src/lib.rs crates/engine/data/table.tsv vendor/dep/src/lib.rs \
    Cargo.lock viewer/mci.ico research/nv-oracle/nv-pure/pure.tsv research/nv-oracle/nv-call/main.rs \
    research/original-check/run.py
in_name engine yes 'a file declared for tests and also built another way is in it' \
    crates/engine/src/part/tests.rs crates/engine/src/both.rs crates/engine/src/one_line.rs \
    crates/engine/src/attribute.rs crates/engine/src/included.rs
in_name engine no 'the crates around the engine are not in it' \
    crates/host/src/lib.rs viewer/src/main.rs distribution/mojave-ci-sections.ini
in_name program yes 'they are in the name of the program' \
    crates/host/src/lib.rs viewer/src/main.rs distribution/mojave-ci-sections.ini crates/engine/src/lib.rs
for scope in engine program; do
    in_name "$scope" no "tests, Markdown, other programs' crates and the record are not in the name of the $scope" \
        crates/engine/tests/it.rs crates/engine/src/tests.rs crates/engine/src/tests/helper.rs \
        crates/engine/src/checks_tests.rs crates/engine/README.md crates/nvinspect/src/main.rs \
        distribution/notices.txt "$record"
done

more crates/engine/tests/it.rs crates/engine/src/tests.rs crates/nvinspect/src/main.rs crates/host/src/lib.rs
commit 'tests, another program and a crate around the engine'
expect 0 'compared with the original, as recorded' 'a change of what the engine is not built from passes'
more crates/engine/src/part/tests.rs
commit 'a tests.rs outside cfg(test)'
expect 1 'Rerun the comparisons with the original' 'a change of a tests.rs that is not declared under cfg(test) fails'
back
printf '00000004\td\n' >>"$repo/research/nv-oracle/nv-pure/pure.tsv"
commit 'another function'
expect 1 'Rerun the comparisons with the original' "a change of nv-pure's function list fails"
back
git -C "$repo" mv crates/engine/src/part/mod.rs crates/engine/src/part.rs
commit 'rename'
expect 1 'Rerun the comparisons with the original' 'a renamed file of the engine fails'
back

more crates/engine/src/lib.rs
commit 'the engine'
git -C "$repo" revert --no-edit HEAD >/dev/null
expect 0 'compared with the original, as recorded' 'a revert brings the recorded files back' HEAD~2

# A Rust file counts by its code. compare SAME|OTHER NAME BEFORE AFTER: the engine has the same
# name with a file that holds BEFORE as with one that holds AFTER, or another one.
compare() {
    printf '%s\n' "$3" >"$engine/src/code.rs"
    was=$(name engine)
    printf '%s\n' "$4" >"$engine/src/code.rs"
    if [ -z "$was" ]; then
        fail "$2: no name"
    elif [ "$was" = "$(name engine)" ]; then
        if [ "$1" = same ]; then ok "$2"; else fail "$2: the name stayed"; fi
    else
        if [ "$1" = other ]; then ok "$2"; else fail "$2: the name changed"; fi
    fi
    rm -- "$engine/src/code.rs"
}
same() { compare same "$@"; }
other() { compare other "$@"; }
same 'a comment does not count' 'fn a() { 1 } // one' 'fn a() { 1 } // two " /*'
same 'nor does a new line of comment' 'fn a() { 1 }' '// "one
// '"'"'two
fn a() { 1 }'
same 'nor a doc comment' '//! one
/// one
fn a() {}' '/*! two */
/** two */
fn a() {}'
same 'nor a block comment in a block comment' 'fn a() { 1 /* a */ + 2 }' 'fn a() { 1 /* b /* " */ c */ + 2 }'
other 'the code after a nested block comment counts' '/* a /* b */ c */ fn a() { 1 }' '/* a /* b */ c */ fn a() { 2 }'
same 'where a line breaks does not count' 'fn a() -> u32 { b + c }' 'fn a() -> u32 {
    b
        + c
}'
other 'an operator counts' 'fn a() { b + c }' 'fn a() { b - c }'
other 'so does a space between two operators' 'fn a() { b && c }' 'fn a() { b & & c }'
other 'a number' 'fn a() { 1 }' 'fn a() { 2 }'
other 'a string' 'const A: &str = "a";' 'const A: &str = "b";'
other 'the spaces in a string' 'const A: &str = "a b";' 'const A: &str = "a  b";'
other 'what follows // in a string' 'const A: &str = "http://a";' 'const A: &str = "http://b";'
other 'what follows /* in a string' 'const A: &str = "/* a */";' 'const A: &str = "/* b */";'
other 'what follows an escaped quote' 'const A: &str = "\" // a";' 'const A: &str = "\" // b";'
other 'what follows an escaped backslash and a string' 'const A: &str = "\\"; const B: u8 = 1;' 'const A: &str = "\\"; const B: u8 = 2;'
other 'a raw string with "# and //' 'const A: &str = r##"a "# // a"##;' 'const A: &str = r##"a "# // b"##;'
other 'a raw string that ends with a backslash' 'const A: &str = r"\"; const B: &str = "// a";' 'const A: &str = r"\"; const B: &str = "// b";'
other 'a byte string' 'const A: &[u8] = b"// a";' 'const A: &[u8] = b"// b";'
other 'a raw byte string' 'const A: &[u8] = br#""// a"#;' 'const A: &[u8] = br#""// b"#;'
other 'a C string' 'const A: &CStr = c"// a";' 'const A: &CStr = c"// b";'
other "the code after the character '\"'" "fn a() { b('\"'); c(1) } // \"" "fn a() { b('\"'); c(2) } // \""
same "a comment after the character '\"' does not" "fn a() { b('\"') } // one" "fn a() { b('\"') } // two"
other "the code after the character '/'" "fn a() { b('/', '/'); c(1) }" "fn a() { b('/', '/'); c(2) }"
same "a comment after the character '/' does not" "fn a() { b('/')/* one */; }" "fn a() { b('/')/* two */; }"
other 'the code after an escaped quote as a character' "fn a() { b('\\'', b'\\'', \"// a\") }" "fn a() { b('\\'', b'\\'', \"// b\") }"
other 'a string after a lifetime' "fn a(b: &'static str) { c::<'_>(\"'// a\") }" "fn a(b: &'static str) { c::<'_>(\"'// b\") }"
same 'a comment after a lifetime does not' "fn a<'a>(b: &'a str) {} // one'" "fn a<'a>(b: &'a str) {} // two\""
other 'a file with a comment that does not end counts by its bytes' 'fn a() {} /* one /* */' 'fn a() {} /* two /* */'
other 'so does one with a string that does not end' '// one
const A: &str = "a;' '// two
const A: &str = "a;'
other 'and one with a bracket that does not close' '// one
fn a() { (}' '// two
fn a() { (}'

# Items under #[cfg(test)].
same 'a test module does not count' '#[cfg(test)]
mod tests {
    #[test]
    fn t() { assert_eq!("}", a()); }
}
fn a() {}' '#[cfg(test)]
mod tests {
    #[test]
    fn t() { assert_eq!("{", b()); }
}
fn a() {}'
same 'nor does the first one of a file' 'fn a() {}' 'fn a() {}

#[cfg(test)]
#[allow(dead_code)]
mod tests { fn t() {} }'
same 'nor a function, a constant and a use for tests' '#![allow(dead_code)]
#[cfg(test)]
pub(crate) const A: [u8; 2] = [1; 2];
#[cfg(test)]
use b::c;
#[cfg(test)]
pub(super) unsafe extern "C" fn d(x: [u8; 4]) -> u32 { 1 }
fn a() {}' '#![allow(dead_code)]
fn a() {}'
other 'the code after a test module counts' '#[cfg(test)]
mod tests { fn t() {} }
fn a() { 1 }' '#[cfg(test)]
mod tests { fn t() {} }
fn a() { 2 }'
other 'the code after an array for tests' '#[cfg(test)]
const A: [u8; 4] = [0; 4];
fn a() { 1 }' '#[cfg(test)]
const A: [u8; 4] = [0; 4];
fn a() { 2 }'
other 'a module that is no longer for tests alone' '#[cfg(test)]
mod tests { fn t() {} }' 'mod tests { fn t() {} }'
other 'an item that is not for tests alone' '#[cfg(any(test, windows))]
fn a() { 1 }' '#[cfg(any(test, windows))]
fn a() { 2 }'
other 'the field after a field for tests' 'struct S { #[cfg(test)] pub a: u8, b: u8 } fn a() {}' 'struct S { #[cfg(test)] pub a: u8, b: u16 } fn a() {}'
other 'the statement after a statement for tests' 'fn a() { #[cfg(test)] b(); c(1); }' 'fn a() { #[cfg(test)] b(); c(2); }'
other 'what goes on after a block for tests' 'fn a() { #[cfg(test)] unsafe { b() } c(1); }' 'fn a() { #[cfg(test)] unsafe { b() } c(2); }'
other 'the arm after a match arm for tests' 'fn a() { match b { #[cfg(test)] union => 1, _ => { 1 } } }' 'fn a() { match b { #[cfg(test)] union => 1, _ => { 2 } } }'
other 'the type after a constant parameter for tests' 'struct S<#[cfg(test)] const N: usize, T> { a: u8 }' 'struct S<#[cfg(test)] const N: usize, T> { a: u16 }'
other 'an attribute that comes to stand before another item' '#[inline]
#[cfg(test)]
fn t() {}
fn a() {}' '#[inline]
fn a() {}'
other 'what is left of a constant for tests' 'fn a() { #[cfg(test)] const A: u8 = { 1 } - b(); }' 'fn a() { - b(); }'
other 'an item for tests that a macro gets' 'm! { #[cfg(test)] fn a() { 1 } }' 'm! { #[cfg(test)] fn a() { 2 } }'
other '#[cfg(test)] in a string' 'const A: &str = "#[cfg(test)] fn a() { 1 }";' 'const A: &str = "#[cfg(test)] fn a() { 2 }";'

# A file that is read as text counts with its comments, unless only a test reads it.
printf '// one\nfn r() {}\n' >"$engine/src/read.rs"
printf 'const R: &str = include_str!("read.rs");\n' >"$engine/src/reads.rs"
one=$(name engine)
printf '// two\nfn r() {}\n' >"$engine/src/read.rs"
that 'a comment in a Rust file that is read as text counts' "$(name engine)" != "$one"
printf '#[cfg(test)]\nconst R: &str = include_str!("read.rs");\n' >"$engine/src/reads.rs"
two=$(name engine)
printf '// one\nfn r() {}\n' >"$engine/src/read.rs"
that 'not when only a test reads it' "$(name engine)" = "$two"
rm -- "$engine/src/read.rs" "$engine/src/reads.rs"

# So does a file of the same name in another folder: a macro or a link can make the program read
# that one.
mkdir -- "$engine/src/sub"
printf '// one\nfn r() {}\n' >"$engine/src/read.rs"
printf '// one\nfn r() {}\n' >"$engine/src/sub/read.rs"
printf 'const R: &str = include_str!("read.rs");\n' >"$engine/src/reads.rs"
one=$(name engine)
printf '// two\nfn r() {}\n' >"$engine/src/sub/read.rs"
that 'a comment in a file of the same name in another folder counts' "$(name engine)" != "$one"
printf 'const R: &str = include_str!("sub/./read.rs");\n' >"$engine/src/reads.rs"
one=$(name engine)
printf '// one\nfn r() {}\n' >"$engine/src/sub/read.rs"
that 'also when the path to it has a `.` in the middle' "$(name engine)" != "$one"
rm -- "$engine/src/read.rs" "$engine/src/sub/read.rs" "$engine/src/reads.rs"
rmdir -- "$engine/src/sub"

# Read in a way the script does not follow, every Rust file counts by its bytes again: the script
# says so, and a comment changes the name, also in a file that nothing reads.
unfollowed() {
    printf '// one\nfn r() {}\n' >"$engine/src/read.rs"
    printf '// one\nfn u() {}\n' >"$engine/src/unread.rs"
    printf '%s\n' "$2" >"$engine/src/reads.rs"
    one=$(name engine 2>/dev/null)
    printf '// two\nfn u() {}\n' >"$engine/src/unread.rs"
    that "$1" "$(name engine 2>/dev/null)" != "$one"
    rm -- "$engine/src/read.rs" "$engine/src/unread.rs" "$engine/src/reads.rs"
}
unfollowed 'a comment counts when the path of what is read is put together' \
    'const R: &str = include_str!(concat!("read", ".rs"));'
printf 'macro_rules! text { ($f:expr) => { include_str!($f) }; }\n' >"$engine/src/passes.rs"
unfollowed 'when a macro of another file passes the path on' 'const R: &str = text!("read.rs");'
rm -- "$engine/src/passes.rs"
unfollowed 'when the file that reads it makes macros' \
    'macro_rules! own { () => { include_str!("read.rs") }; }'
unfollowed 'when the string is a raw one' 'const R: &str = include_str!(r"read.rs");'
unfollowed 'when the file is from elsewhere' 'const R: &str = include_str!("../../../elsewhere.rs");'
unfollowed 'when the path goes up behind the name of a folder' \
    'const R: &str = include_str!("part/../read.rs");'
printf 'const R: &str = include_str!("read.rs");\n' >"$engine/src/part.inc"
unfollowed 'when a file that is no Rust file reads it' 'include!("part.inc");'
rm -- "$engine/src/part.inc"
ln -s read.rs "$engine/src/link.rs"
unfollowed 'when it is read through a link' 'const R: &[u8] = include_bytes!("link.rs");'
rm -- "$engine/src/link.rs"
printf 'const R: &str = include_str!(concat!("read", ".rs"));\n' >"$engine/src/reads.rs"
said=$(cd -- "$repo" && python3 scripts/check --game-code 2>&1 >/dev/null)
case $said in
*'every Rust file counts by its bytes'*) ok 'and the script says that it does not follow it' ;;
*) fail "the script does not say that it does not follow a path put together: $said" ;;
esac
rm -- "$engine/src/reads.rs"

printf '// a comment\n#[cfg(test)]\nmod more_tests { fn t() {} }\n' >>"$engine/src/lib.rs"
commit 'a comment and a test'
expect 0 'compared with the original, as recorded' 'commits of only comments and tests pass on the record as it is'
back

# A pull request is checked as its merge into main.
main=$(git -C "$repo" symbolic-ref --short HEAD)
git -C "$repo" checkout -q -b change
printf 'pub fn f3() {}\n' >>"$engine/src/lib.rs"
commit 'a change of the engine'
git -C "$repo" checkout -q "$main"
more viewer/src/main.rs
commit 'main moves around the engine'
git -C "$repo" checkout -q --detach
git -C "$repo" merge -q --no-ff --no-edit change
expect 1 'first merge the current main into your branch' "a pull request's merge without the comparisons fails" 'HEAD^1'
git -C "$repo" checkout -q change
record_now
commit 'rerun on the branch'
git -C "$repo" checkout -q --detach "$main"
git -C "$repo" merge -q --no-ff --no-edit change
expect 0 'compared with the original, as recorded' "a pull request's record holds while main leaves the engine alone" 'HEAD^1'
git -C "$repo" checkout -q "$main"
more crates/engine/src/part/mod.rs
record_now
commit 'main changes the engine'
if git -C "$repo" merge -q --no-ff --no-edit change >/dev/null 2>&1; then
    fail 'a record of an older engine of main merged without a conflict'
else
    ok 'a record of an older engine of main conflicts with main'
    git -C "$repo" merge --abort
fi

# What the record must hold.
grep -v "^pure-default$tab" "$repo/$record" >"$tmp/record"
cp -- "$tmp/record" "$repo/$record"
commit 'a line less'
expect 1 'no line of pure-default on the engine marked gate' 'a record without one of the gating comparisons fails'
back
sed "s/^pure-default${tab}engine/pure-default${tab}program/" "$repo/$record" >"$tmp/record"
cp -- "$tmp/record" "$repo/$record"
commit 'another scope'
expect 1 'no line of pure-default on the engine marked gate' 'a gating comparison in another scope fails'
back
grep "^pure-default$tab" "$repo/$record" >>"$repo/$record.more"
cat -- "$repo/$record.more" >>"$repo/$record"
rm -- "$repo/$record.more"
commit 'a line twice'
expect 1 'more than one line of pure-default marked gate' 'two lines of one gating comparison fail'
back
printf 'pure-default\tgate\tname\n' >>"$repo/$record"
commit 'half a line'
expect 1 'not a line of comparison, scope' 'a malformed line fails'
back
printf 'other\tengine\tgate\tname\t2026-01-01\tresult\n' >>"$repo/$record"
commit 'an unknown comparison'
expect 1 'scripts/check knows no such comparison' 'a gating comparison that scripts/check does not know fails'
back
git -C "$repo" rm -q "$record"
commit 'no record'
expect 1 "$record: " 'a missing record fails'
back

mkdir -p -- "$repo/crates/play-patch/src"
printf 'pub fn funcs() -> Vec<(u32, AbiFn)> {\n    Vec::new()\n}\n' >"$repo/crates/play-patch/src/lib.rs"
commit 'the patch crate'
expect 0 'compared with the original, as recorded' 'an empty patch crate passes'
printf 'pub fn funcs() -> Vec<(u32, AbiFn)> {\n    vec![(0x401000, patched)]\n}\n' >"$repo/crates/play-patch/src/lib.rs"
commit 'a patch'
expect 1 'funcs() is not empty' 'a patch in the patch crate fails'
back

# run.py, with a cargo that builds nothing and an nv-pure that gives what `gives` wrote.
fake=$tmp/fake
mkdir -- "$fake" "$tmp/out"
cat >"$tmp/cargo" <<'EOF'
#!/bin/sh
printf '{"reason":"compiler-artifact","executable":"%s"}\n' "$(cat -- "$FAKE/program")"
EOF
# cargo builds in a folder of its own: <folder>/<profile>/nv-pure.
program=$tmp/build/release/nv-pure
mkdir -p -- "$tmp/build/release"
printf '%s\n' "$program" >"$fake/program"
cat >"$program" <<'EOF'
#!/bin/sh
printf '%s %s\n' "$NV_TYPED" "$*" >>"$FAKE/calls"
[ -z "${PROTON_PREFIX:-}" ] || printf '%s\n' "$PROTON_PREFIX" >>"$FAKE/prefixes"
# With $FAKE/meet, it waits up to 5 s for another nv-pure that runs at the same time, and
# writes $FAKE/met when it saw one.
if [ -f "$FAKE/meet" ]; then
    mkdir -p -- "$FAKE/at"
    : >"$FAKE/at/$$"
    tries=0
    while [ ! -f "$FAKE/met" ] && [ "$tries" -lt 5 ]; do
        if [ "$(ls -- "$FAKE/at" | wc -l)" -gt 1 ]; then
            : >"$FAKE/met"
        else
            sleep 1
            tries=$((tries + 1))
        fi
    done
    rm -f -- "$FAKE/at/$$"
fi
[ ! -f "$FAKE/outcomes.tsv" ] || cp -- "$FAKE/outcomes.tsv" "$NV_ORACLE_OUT/outcomes.tsv"
cp -- "$FAKE/vectors.jsonl" "$NV_ORACLE_OUT/vectors.jsonl"
[ ! -f "$FAKE/change" ] || printf 'fn more() {}\n' >>"$(cat -- "$FAKE/change")"
cat -- "$FAKE/log"
exit "$(cat -- "$FAKE/status")"
EOF
chmod +x "$tmp/cargo" "$program"
# An original program is a file that holds its version: 1.4.0.525, and 1.4.0.524.
exe=$tmp/FalloutNV.exe
printf '\275\004\357\376\000\000\001\000\004\000\001\000\015\002\000\000' >"$exe"
printf '\275\004\357\376\000\000\001\000\004\000\001\000\014\002\000\000' >"$tmp/older.exe"
# What cargo says nv-pure is built from: files of the engine, a folder, a file outside the
# repository and one that the build itself wrote.
built_from() {
    built=$(cat -- "$fake/program")
    printf '%s:' "$built" >"$built.d"
    for file; do printf ' %s' "$file" >>"$built.d"; done
    printf '\n' >>"$built.d"
}
mkdir -p -- "$tmp/build/release/build/engine/out"
printf 'pub fn made() {}\n' >"$tmp/build/release/build/engine/out/made.rs"
sources="$engine/src/lib.rs $engine/src/part/../../data/table.tsv $engine/src $tmp/cargo"
sources="$sources $tmp/build/release/build/engine/out/made.rs"
built_from $sources
# gives FUNCTIONS SKIPPED INPUTS STATUS: what nv-pure prints and ends with in the next runs. On
# standard input the inputs that are not equal, as "input kind [the engine's outcome]" lines.
# The inputs it says it ran are those of `inputs`: "function:how many" words, with a third part
# for other inputs than the function has without it.
all_inputs='00000001:4 00000002:4 00000003:992'
inputs=$all_inputs
gives() {
    {
        printf 'vector\tkind\trust\n'
        sed "s/ /$tab/;s/ /$tab/"
    } >"$fake/outcomes.tsv"
    awk -v inputs="$inputs" 'BEGIN {
        count = split(inputs, word, " ")
        for (w = 1; w <= count; w++) {
            split(word[w], part, ":")
            for (i = 0; i < part[2]; i++)
                printf "{\"id\":\"%s_%d\",\"fn\":\"0x%s\",\"args\":[\"%s\"]}\n", part[1], i, part[1], part[3]
        }
    }' >"$fake/vectors.jsonl"
    equal=$(($3 + 1 - $(wc -l <"$fake/outcomes.tsv")))
    printf 'functions run %s, skipped %s, vectors %s\n  Match: %s\n' "$1" "$2" "$3" "$equal" >"$fake/log"
    printf '%s\n' "$4" >"$fake/status"
}
# runs STATUS TEXT NAME [ARGUMENT...]: run.py ends with STATUS and prints TEXT.
runs() {
    want=$1 text=$2 title=$3
    shift 3
    status=0
    rm -f -- "$fake/calls" "$fake/prefixes"
    out=$(cd -- "$repo" && CARGO="$tmp/cargo" FAKE="$fake" OUT="$tmp/out" NV_ORACLE_EXE="$exe" \
        python3 research/original-check/run.py "$@" 2>&1) || status=$?
    if [ "$status" = "$want" ] && printf '%s\n' "$out" | grep -qF -- "$text"; then
        ok "$title"
    else
        fail "$title: status $status, wanted $want with \"$text\"" "$out"
    fi
}
# without TEXT NAME: the last run of run.py did not print TEXT.
without() {
    if printf '%s\n' "$out" | grep -qF -- "$1"; then fail "$2: it printed \"$1\"" "$out"; else ok "$2"; fi
}
# lists PATTERN: how many lines of the four lists match.
lists() {
    cat -- "$repo"/research/original-check/pure-*.tsv | grep -c -- "$1"
}
unchanged() {
    if git -C "$repo" diff --quiet -- research/original-check; then ok "$1"; else fail "$1"; fi
}
known='00000001_0 Mismatch eax=1 edx=2
00000001_1 ExeImport
00000002_0 ExeTimeout'

printf '%s\n' "$known" | gives 3 0 1000 1
runs 1 'has no list yet' 'a comparison without a list fails'
unchanged 'and leaves the record alone'
exe=$tmp/older.exe
runs 1 'is 1.4.0.524, the comparisons are with FalloutNV.exe 1.4.0.525' 'another version of the original program is refused'
exe=$tmp/cargo
runs 1 'is of no version, the comparisons are with' 'so is a file that names no version'
exe=$tmp/none
runs 1 'NV_ORACLE_EXE: ' 'and a file that is not there'
exe=$tmp/FalloutNV.exe
{
    printf '%s\n' "$known"
    i=0
    while [ "$i" -lt 10 ]; do
        printf '00000003_%s ExeTimeout\n' "$i"
        i=$((i + 1))
    done
} | gives 3 0 1000 1
runs 1 'the original did not finish 11 more inputs in time: not accepted' \
    '--accept refuses a first list in which the original did not finish one input in a hundred' --accept
printf '%s\n' "$known" | gives 3 0 1000 1
runs 0 'passed; wrote' '--accept writes the lists and the record' --accept
that 'the four comparisons are the two mixes of code under the two control words' "$(sort "$fake/calls" | tr '\n' ';')" = \
    'all check;all check --fpcw 0x007F;off check;off check --fpcw 0x007F;'
that 'each list holds the inputs that are not equal' \
    "$(cat "$repo"/research/original-check/pure-*.tsv | grep -c "^0000000[12]_[01]$tab")" = 12
that 'and the numbers of its run' "$(cat "$repo"/research/original-check/pure-*.tsv | grep -c '^# 3 functions, 1000 inputs$')" = 4
that 'functions.tsv names the functions of the run with the numbers of their inputs' \
    "$(grep -c -e "^00000001${tab}4$tab" -e "^00000002${tab}4$tab" -e "^00000003${tab}992$tab" "$repo/research/original-check/functions.tsv")" = 3
that "the record names the original program's file" "$(grep -c "; the original's file: sha256 $(python3 -c '
import hashlib, sys
print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest()[:16])' "$exe")\$" "$repo/$record")" = 4
that 'the record names the engine as it is with the lists' \
    "$(grep -c "^pure-.*${tab}engine${tab}gate${tab}$(name engine)$tab" "$repo/$record")" = 4
that 'and keeps its other lines' "$(grep -c -e "^route$tab" -e '^# a comment' "$repo/$record")" = 2
commit 'the lists'
expect 0 'compared with the original, as recorded' "scripts/check takes run.py's record"
runs 0 'passed; wrote' 'the listed outcomes pass'
# Under Proton, comparisons that run at a time get a prefix each; one at a time, they share one.
JOBS=2 PROTON_PREFIX=$tmp/prefix
export JOBS PROTON_PREFIX
mkdir -- "$tmp/prefix-pure-translated" "$tmp/prefix-pure-default" "$tmp/prefix-pure-translated-24bit"
runs 1 "no Proton prefix $tmp/prefix-pure-default-24bit: make each once" \
    'two at a time need the prefix of each to be there'
that 'and nothing runs without one' "$(cat -- "$fake/calls" 2>/dev/null | wc -l)" = 0
mkdir -- "$tmp/prefix-pure-default-24bit"
: >"$fake/meet"
runs 0 'passed; wrote' 'two comparisons at a time pass as well'
that 'each in a prefix of its own' "$(sort "$fake/prefixes" | tr '\n' ';')" = \
    "$tmp/prefix-pure-default;$tmp/prefix-pure-default-24bit;$tmp/prefix-pure-translated;$tmp/prefix-pure-translated-24bit;"
that 'and two of them ran at a time' "$(ls -- "$fake" | grep -c '^met$')" = 1
rm -f -- "$fake/meet" "$fake/met"
unset JOBS
runs 0 'passed; wrote' 'and one at a time'
that 'in the one prefix' "$(sort -u "$fake/prefixes" | tr '\n' ';')" = "$tmp/prefix;"
# nv-call.sh starts in another folder than run.py.
PROTON_PREFIX=some/prefix
runs 0 'passed; wrote' 'a prefix named from the folder of the run passes'
that 'and is handed on as a full path' "$(sort -u "$fake/prefixes" | tr '\n' ';')" = "$(cd -- "$repo" && pwd -P)/some/prefix;"
unset PROTON_PREFIX
printf 'nv-call stopped before its header (exit Some(1)): starting it again\n' >>"$fake/log"
runs 0 'pure-default: starts of nv-call that ended before its header and were tried again: 1' \
    'a start of nv-call that was tried again is named'

printf '%s\n00000003_0 Mismatch eax=5\n' "$known" | gives 3 0 1000 1
runs 1 'not as listed: 00000003_0 was Match, is Mismatch' 'a new difference fails'
unchanged 'and leaves the record alone'
printf '%s\n' "$known" | sed 's/eax=1/eax=7/' | gives 3 0 1000 1
runs 1 'another outcome of the engine: 00000001_0 (Mismatch)' 'a listed difference with another outcome of the engine fails'
printf '%s\n' "$known" | grep -v Mismatch | gives 3 0 1000 0
runs 1 'not as listed: 00000001_0 was Mismatch, is Match' 'a listed difference that is gone needs --accept'
printf '%s\n00000003_0 OutOfImageRead eax=5\n' "$known" | gives 3 0 1000 1
runs 1 'not as listed: 00000003_0 was Match, is OutOfImageRead' 'an equal input that is no longer compared fails'
inputs='00000001:4 00000002:4 00000003:991'
printf '%s\n' "$known" | gives 3 0 999 1
runs 1 '1 functions are new or have other inputs than in the run of the lists, 0 are no longer run: 00000003' \
    'a run of fewer inputs than its list fails'
inputs='00000001:4 00000002:996'
printf '%s\n' "$known" | gives 2 1 1000 1
runs 1 'ran 2 of the 3 listed functions and skipped 1' 'a run that skips functions fails'
runs 1 'ran 2 of the 3 listed functions and skipped 1' 'also with --accept' --accept
unchanged 'which then writes nothing'
printf '%s\n' "$known" | gives 3 0 1000 1
runs 1 'vectors.jsonl does not fit what nv-pure printed' 'inputs that do not fit the numbers nv-pure printed fail'
inputs=$all_inputs
printf '%s\n' "$known" | gives 3 0 1000 0
runs 1 'does not fit what nv-pure printed' 'a status of nv-pure that does not fit its outcomes fails'
printf '%s\n' "$known" | gives 3 0 1000 1
sed 's/Match: 997/Match: 998/' "$fake/log" >"$tmp/log"
cp -- "$tmp/log" "$fake/log"
runs 1 'does not fit what nv-pure printed' 'so does a number of equal inputs that does not'
printf '%s\n' "$known" | gives 3 0 1000 101
runs 1 'nv-pure did not finish' 'an nv-pure that breaks off fails'
printf '%s\n' "$known" | gives 3 0 1000 1
rm -- "$fake/outcomes.tsv"
runs 1 'nv-pure did not finish' 'the outcomes of an earlier run are not read again'

# The original varies from run to run.
printf '%s\n00000003_1 ExeSlow\n' "$known" | grep -v ExeTimeout | gives 3 0 1000 1
runs 0 'the original varies: 00000002_0 was ExeTimeout, is Match' 'a few inputs may move between equal and not finished in time'
printf '%s\n00000003_1 DataFlowMiss\n' "$known" | gives 3 0 1000 1
runs 0 'the original varies: 00000003_1 was Match, is DataFlowMiss' 'also as a DataFlowMiss without an outcome of the engine'
printf '%s\n00000003_1 DataFlowMiss panic: read\n' "$known" | gives 3 0 1000 1
runs 1 'not as listed: 00000003_1 was Match, is DataFlowMiss' 'not as one with an outcome'
printf '%s\n' "$known" | sed 's/ExeTimeout/BothFailed panic: divide/' | gives 3 0 1000 1
runs 0 'the original varies: 00000002_0 was ExeTimeout, is BothFailed' 'one that did not finish in time may fail on both sides'
printf '%s\n' "$known" | sed 's/Mismatch eax=1 edx=2/ExeSlow/' | gives 3 0 1000 0
runs 1 'not as listed: 00000001_0 was Mismatch, is ExeSlow' 'a listed difference that did not finish in time fails'
git -C "$repo" checkout -q -- research/original-check
printf '%s\n00000003_1 ExeSlow\n' "$known" | grep -v ExeTimeout | gives 3 0 1000 1
runs 0 'the original varies: 00000002_0 was ExeTimeout, is Match' '--accept names the inputs that the original alone moved' --accept
unchanged 'and keeps their lines as they are'
{
    printf '%s\n' "$known"
    i=0
    while [ "$i" -lt 11 ]; do
        printf '00000003_%s ExeTimeout\n' "$i"
        i=$((i + 1))
    done
} | gives 3 0 1000 1
runs 1 'more than 10' 'eleven inputs may not'
runs 1 'the original did not finish 11 more inputs in time: not accepted' 'and --accept refuses them' --accept
unchanged 'and writes nothing'
printf '%s\n00000003_2 BothFailed panic: read at 1\n' "$known" | gives 3 0 1000 1
runs 0 'not as listed: 00000003_2 was Match, is BothFailed' '--accept names what it takes' --accept
printf '%s\n00000003_2 OutOfImageRead panic: read at 1\n' "$known" | gives 3 0 1000 1
runs 0 'the original varies: 00000003_2 was BothFailed, is OutOfImageRead' 'a read outside the program may come out as the other kind of it'
printf '%s\n00000003_2 OutOfImageRead panic: read at 2\n' "$known" | gives 3 0 1000 1
runs 1 'not as listed: 00000003_2 was BothFailed, is OutOfImageRead' 'not with another outcome of the engine'
printf '%s\n00000003_2 ExeSlow\n' "$known" | gives 3 0 1000 1
runs 0 'the original varies: 00000003_2 was BothFailed, is ExeSlow' 'an input that fails on both sides may not finish in time'
git -C "$repo" checkout -q -- research/original-check
# eleven KIND: the known outcomes and eleven inputs of one kind with one outcome of the engine.
eleven() {
    printf '%s\n' "$known"
    i=10
    while [ "$i" -lt 21 ]; do
        printf '00000003_%s %s panic: read at 1\n' "$i" "$1"
        i=$((i + 1))
    done
}
eleven BothFailed | gives 3 0 1000 1
runs 0 'not as listed: 00000003_20 was Match, is BothFailed' '--accept takes eleven new lines' --accept
eleven OutOfImageRead | gives 3 0 1000 1
runs 1 'more than 10' 'eleven reads outside the program may not come out as the other kind'
runs 0 'more than 10: taken from this run' '--accept takes more than ten that the original alone moved from the run' --accept
that 'and writes them' "$(cat "$repo"/research/original-check/pure-*.tsv | grep -c "${tab}OutOfImageRead$tab")" = 44
git -C "$repo" checkout -q -- research/original-check

# nv-pure's function list changes: no earlier run holds a function that is new or has other inputs.
cp -- "$repo/research/nv-oracle/nv-pure/pure.tsv" "$tmp/pure.tsv"
printf '00000004\td\n' >>"$repo/research/nv-oracle/nv-pure/pure.tsv"
inputs="$all_inputs 00000004:3"
new='00000004_0 ExeTimeout
00000004_1 ExeTimeout
00000004_2 ExeTimeout'
printf '%s\n%s\n' "$known" "$new" | gives 4 0 1003 1
runs 1 '1 functions are new or have other inputs than in the run of the lists, 0 are no longer run: 00000004' \
    'a function that the lists do not know fails'
runs 0 'of a new function or of new inputs: 00000004_0 is ExeTimeout' '--accept takes a new function as it came out' --accept
that 'and lists its inputs that the original did not finish' "$(lists "^00000004_[012]${tab}ExeTimeout")" = 12
that 'functions.tsv names it' "$(grep -c "^00000004${tab}3$tab" "$repo/research/original-check/functions.tsv")" = 1
runs 0 'passed; wrote' 'the next run holds it to them'
without 'the original varies' 'and takes none of them for a change of the original'
printf '00000005\te\n' >>"$repo/research/nv-oracle/nv-pure/pure.tsv"
inputs="$all_inputs 00000004:3 00000005:111"
# slow N: the outcomes with N inputs of the new function that the original does not finish.
slow() {
    printf '%s\n%s\n' "$known" "$new"
    i=0
    while [ "$i" -lt "$1" ]; do
        printf '00000005_%s ExeSlow\n' "$i"
        i=$((i + 1))
    done
}
slow 12 | gives 5 0 1114 1
runs 1 'the original did not finish 12 inputs of new functions in time: not accepted' \
    '--accept refuses new functions with more unfinished inputs than one in a hundred of all' --accept
that 'and writes none of them' "$(lists '^00000005_')" = 0
slow 11 | gives 5 0 1114 1
runs 0 'of a new function or of new inputs: 00000005_10 is ExeSlow' \
    '--accept takes a new function with eleven inputs that the original does not finish in time' --accept
that 'and lists them' "$(lists "^00000005_[0-9]*${tab}ExeSlow")" = 44
grep -v '^00000002' "$repo/research/nv-oracle/nv-pure/pure.tsv" >"$tmp/fewer.tsv"
cp -- "$tmp/fewer.tsv" "$repo/research/nv-oracle/nv-pure/pure.tsv"
inputs='00000001:4 00000003:992 00000004:3 00000005:111'
slow 11 | grep -v '^00000002' | gives 4 0 1110 1
runs 1 '0 functions are new or have other inputs than in the run of the lists, 1 are no longer run: 00000002' \
    'a function that is no longer run fails'
runs 0 'no longer run: 00000002_0 was ExeTimeout' '--accept names its lines' --accept
that 'and drops them' "$(lists '^00000002_')" = 0
that 'functions.tsv no longer names it' "$(grep -c '^00000002' "$repo/research/original-check/functions.tsv")" = 0
runs 0 'passed; wrote' 'the next run passes'
without 'the original varies' 'and misses no input of it'
cp -- "$tmp/pure.tsv" "$repo/research/nv-oracle/nv-pure/pure.tsv"
git -C "$repo" checkout -q -- research/original-check
inputs='00000001:4 00000002:4:other 00000003:992'
printf '%s\n' "$known" | grep -v ExeTimeout | gives 3 0 1000 1
runs 1 '1 functions are new or have other inputs than in the run of the lists, 0 are no longer run: 00000002' \
    'other inputs of a function fail'
runs 0 'of a new function or of new inputs: 00000002_0 is Match' '--accept takes them as they came out' --accept
that 'and keeps no line of the earlier input' "$(lists '^00000002_')" = 0
git -C "$repo" checkout -q -- research/original-check
inputs=$all_inputs

# What is read before the run, which takes an hour.
printf '%s\n' "$known" | gives 3 0 1000 1
printf '00000003_5\tMismatch\n' >>"$repo/research/original-check/pure-default.tsv"
runs 1 'not a line of input, kind and outcome' 'a list with half a line fails'
that 'before nv-pure runs' "$(find "$fake" -name calls | wc -l)" -eq 0
git -C "$repo" checkout -q -- research/original-check
printf '00000001_0\tMismatch\tabc\n' >>"$repo/research/original-check/pure-default.tsv"
runs 1 'or a second line of the input: 00000001_0' 'so does a list with two lines of an input'
git -C "$repo" checkout -q -- research/original-check
rm -- "$repo/research/original-check/functions.tsv"
runs 1 'functions.tsv: missing' 'lists without functions.tsv fail'
git -C "$repo" checkout -q -- research/original-check
grep -v '^00000003' "$repo/research/original-check/functions.tsv" >"$tmp/functions.tsv"
cp -- "$tmp/functions.tsv" "$repo/research/original-check/functions.tsv"
runs 1 'is not of the run that the lists are from' 'so does a functions.tsv of another run'
runs 1 'remove the lists and write them anew with --accept' 'and --accept alone does not help' --accept
rm -- "$repo"/research/original-check/pure-*.tsv
runs 0 'passed; wrote' 'without the lists it writes them anew' --accept
unchanged 'as they were'
git -C "$repo" checkout -q -- research/original-check
runs 1 '--only: addresses of functions' '--only without an address is refused' --only ''
runs 1 '--only: addresses of functions' 'so is one with what is no address' --only 00000001,main

inputs='00000001:4'
printf '%s\n' "$known" | grep '^00000001' | gives 1 2 4 1
runs 0 'passed; the record is left alone' '--only holds the named functions to their lines' --only 00000001
that 'and runs them alone' "$(sort -u "$fake/calls" | tr '\n' ';')" = \
    'all check --fpcw 0x007F --only 00000001;all check --only 00000001;off check --fpcw 0x007F --only 00000001;off check --only 00000001;'
unchanged 'and leaves the record alone'
printf '%s\n' "$known" | grep '^00000001' | sed 's/eax=1/eax=7/' | gives 1 2 4 1
runs 1 'another outcome of the engine: 00000001_0 (Mismatch)' 'a difference fails with --only too' --only 00000001
runs 1 'ran 1 of the 2 functions named' '--only with a function that is not in the list fails' --only 00000001,0x9
inputs='00000001:4:other'
printf '%s\n' "$known" | grep '^00000001' | gives 1 2 4 1
runs 1 '1 functions are new or have other inputs than in the run of the lists' 'so does --only with other inputs of the function' \
    --only 00000001
inputs=''
: | gives 0 3 0 0
runs 1 'ran 0 of the 1 functions named' 'so does --only with none of the list' --only 00000009
runs 1 'leave out --only' '--accept with --only is refused' --accept --only 00000001

inputs=$all_inputs
printf '%s\n' "$known" | gives 3 0 1000 1
built_from $sources "$repo/crates/host/src/lib.rs"
runs 1 "the engine's name leaves out (scripts/check): crates/host/src/lib.rs" 'an nv-pure built from a file outside the name of the engine fails'
built_from $sources "$engine/ignored/new.rs"
runs 1 "the engine's name leaves out (scripts/check): crates/engine/ignored/new.rs" 'so does one built from a file that git ignores'
# A build folder inside the repository, which git ignores: what the build wrote there is its own.
mkdir -p -- "$repo/ignored/release/build/engine/out"
cp -- "$program" "$repo/ignored/release/nv-pure"
printf 'pub fn made() {}\n' >"$repo/ignored/release/build/engine/out/made.rs"
printf '%s\n' "$repo/ignored/release/nv-pure" >"$fake/program"
built_from "$engine/src/lib.rs" "$repo/ignored/release/build/engine/out/made.rs"
runs 0 'passed; wrote' 'what a build folder inside the repository holds is the build'"'"'s own'
# Only what git ignores there: a file of the repository in the build folder counts as any other.
printf 'pub fn kept() {}\n' >"$repo/ignored/release/kept.rs"
git -C "$repo" add -f -- ignored/release/kept.rs
built_from "$engine/src/lib.rs" "$repo/ignored/release/kept.rs"
runs 1 "the engine's name leaves out (scripts/check): ignored/release/kept.rs" 'a file of the repository in the build folder is not'
git -C "$repo" rm -q --cached -- ignored/release/kept.rs
printf '%s\n' "$program" >"$fake/program"
built_from $sources
printf '%s\n' "$engine/src/lib.rs" >"$fake/change"
runs 1 'changed during the run' 'a change of the engine during the run fails'
rm -- "$fake/change"
runs 0 'passed; wrote' 'a pass on the changed engine writes its name'
printf '# a note' >>"$repo/$record"
runs 0 'passed; wrote' 'a pass writes the record again'
without "the original's file is another" 'and names no other file of the original'
that 'a last line of the record without its end stays a line of its own' "$(grep -c '^# a note$' "$repo/$record")" = 1
printf '\275\004\357\376\000\000\001\000\004\000\001\000\015\002\000\000 patched' >"$tmp/patched.exe"
exe=$tmp/patched.exe
runs 0 "note: the original's file is another than in the record before" 'a run on another file of the same version says so'
exe=$tmp/FalloutNV.exe
commit 'a change with the comparisons'
expect 0 'compared with the original, as recorded' 'and scripts/check takes the change'

printf '%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" = 0 ]
