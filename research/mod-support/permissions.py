"""List the calls omitted by differential tests. Run from the repository root.

The engine's typed_interface.rs::scan_test_list separately checks overridable
addresses. It considers whole slices but only files with typed_ in their name.
"""
from collections import Counter, defaultdict
from functools import cache
from pathlib import Path
import re
import sys

TESTS = Path("crates/engine/tests")
TYPED = Path("crates/engine-typed/src")
HEX = r"0x[\da-fA-F_]+"
FUNCTION = re.compile(r"\bfn\s+(\w+)\s*\(([^{};]*?)\)\s*[^;{}]*\{")
MASK = re.compile(r'r(#*)".*?"\1|' + r''''"'|//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"''', re.S)


@cache
def source(path):
    return MASK.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), path.read_text(encoding="utf8"))


def arguments(text, start):
    """Split at commas outside nested groups."""
    result = []
    depth = 0
    for m in re.compile(r"\|[\w ,]+\||[][(){},]").finditer(text, start):
        if m[0].startswith("|"):
            continue
        if m[0] in "([{":
            depth += 1
        elif m[0] in ")]}" and depth:
            depth -= 1
        elif not depth:
            value = text[start:m.start()].strip()
            if value:
                result.append(value)
            if m[0] != ",":
                return result
            start = m.end()
    raise ValueError("unclosed argument list")


def root(path):
    if TESTS not in path.parents:
        return path
    return TESTS / (path.relative_to(TESTS).parts[0].removesuffix(".rs") + ".rs")


@cache
def constants(path):
    result = {}
    for key, value in re.findall(r"\bconst\s+(\w+)\s*:[^=]+?=\s*([^;]+);", source(path)):
        result[key] = value if result.get(key, value) == value else None
    return result


def values(path, expr, env):
    expr = expr.strip().lstrip("&").strip()
    if expr.isdecimal():
        return [int(expr)]
    if re.fullmatch(HEX, expr):
        return [int(expr, 16)]
    if expr.startswith("[") and expr.endswith("]"):
        return [v for item in arguments(expr, 1) for v in values(path, item, env)]
    if expr in env:
        return env[expr]()
    if match := re.fullmatch(r"([\w:]+)\[(\d+)(\.\.)?\]", expr):
        items = values(path, match[1], env)
        index = int(match[2])
        return items[index:] if match[3] else [items[index]]
    if expr.startswith("engine_typed::"):
        parts = expr.split("::")
        path = TYPED / parts[1] / (parts[2] + ".rs")
        expr = parts[-1]
    if expr.startswith("super::"):
        parts = expr.split("::")
        path = root(path) if len(parts) == 2 else path.with_name(parts[1] + ".rs")
        expr = parts[-1]
    if expr not in constants(path) and TESTS in path.parents and path != root(path):
        path = root(path)
    if expr in constants(path):
        if constants(path)[expr] is None:
            raise ValueError(f"{path}: ambiguous constant {expr}")
        return values(path, constants(path)[expr], {})
    raise ValueError(f"{path}: unknown address or list {expr!r}")


def omitted(path, before, arg, env):
    def read(expr):
        return values(path, expr, env)

    if path.name == "arena.rs" and arg == "&inline":
        # The arena joins three modules' lists and can keep the manager calls visible.
        builder = before.split("let mut inline =")[1]
        lists = re.findall(r"engine_typed::interface::[\w:]+::(?:ADDRESSES|IN_PLACE)", builder)
        if len(lists) != 3 or re.findall(r"\binline\s*\.\s*(\w+)", builder) != ["push"]:
            raise ValueError("unrecognised arena list builder")
        options, replacement = env["options"]()
        extras = [addr for part in lists[1:] for addr in read(part)]
        if replacement is not None:
            keep = re.search(r"matches!\(address, ([^)]+)", builder)[1]
            excluded = set(read("[" + keep.replace("|", ",") + "]"))
            return list(replacement) + [a for a in extras if a not in excluded]
        return read(lists[0]) + extras
    name = arg.lstrip("&")
    # Sequential rebindings at function scope replace the previous list (facegen).
    bindings = list(re.finditer(r"\blet\s+(mut\s+)?" + re.escape(name) + r"\b", before))
    nested = any(before.count("{", 0, m.start()) != before.count("}", 0, m.start())
                 for m in bindings)
    if (len(bindings) > 1 and nested) or any(m[1] for m in bindings) or (bindings and name in env):
        raise ValueError(f"mutable or shadowed list {name}")
    local = re.findall(r"\blet\s+" + re.escape(name) + r"\s*(?::[^=]+)?=\s*([^;]+);", before)
    if not local:
        return read(arg)
    expr = local[-1]
    if expr.startswith("in_place_but("):
        items, skip = arguments(expr, expr.index("(") + 1)
    elif ".filter(" in expr and ".collect" in expr:
        compact = re.sub(r"\s+", "", expr)
        filtered = re.fullmatch(
            r"\(?([\w:]+)\.(?:into_)?iter\(\)(?:\.copied\(\))?\)?"
            r"\.filter\(\|&?(\w+)\|(.+)\)\.collect(?:::<Vec<_>>)?\(\)", compact)
        if not filtered:
            raise ValueError(f"unknown list builder {expr}")
        items, var, predicate = filtered.groups()
        if match := re.fullmatch(rf"\*?{var}!=(.+)", predicate):
            skip = match[1]
        elif match := re.fullmatch(rf"!(.+)\.contains\({var}\)", predicate):
            skip = match[1]
        elif match := re.fullmatch(rf"!matches!\(\*{var},([\w|]+)\)", predicate):
            skip = "[" + match[1].replace("|", ",") + "]"
        else:
            raise ValueError(f"unknown list filter {predicate}")
    else:
        return read(expr)
    excluded = set(read(skip))
    return [a for a in read(items) if a not in excluded]


def scan(paths, seeds=None):
    """Propagate a grant back through Diff helpers to each concrete test subject."""
    files = {path: source(path) for path in paths}
    functions = {}
    for path, text in files.items():
        matches = list(FUNCTION.finditer(text))
        for i, m in enumerate(matches):
            end = matches[i + 1].start() if i + 1 < len(matches) else len(text)
            params = [p.split(":")[0].strip() for p in arguments(text, m.start(2))]
            functions[path, m.end()] = m[1], params, text[m.end():end]

    definitions = {(path, name) for (path, _), (name, _, _) in functions.items()}

    # A different arity rules out this helper. Require a local definition that
    # accounts for the call before discarding it, even for a method.
    arities = set()
    for (path, _), (name, params, _) in functions.items():
        method = params[:1] == ["self"]
        arities.add((path, name, method, len(params) - int(method)))

    class NeedArgument(ValueError):
        pass

    def missing():
        raise NeedArgument

    @cache
    def subjects(key):
        text = functions[key][2]
        return [(m.start(), int(m[1], 16)) for m in re.finditer(
            r"(?:entry!|Diff::new\(\s*)\s*\(\s*(" + HEX + r")\s*,", text)]

    @cache
    def imported(path, name):
        return re.search(rf"\buse [^;]*::{name};", files[path])

    @cache
    def sites(key):
        name, params, _ = functions[key]
        method = params[:1] == ["self"]
        names = params[1:] if method else params
        pattern = re.compile((r"\.\s*" if method else r"(?<!\.)\b") + name + r"\s*\(")
        callback = re.compile(r"\.(?:with|with_fixture|pass|by)\(\s*" + name + r"\s*\)")
        results = []
        for caller, (_, _, code) in functions.items():
            if caller[0] != key[0] and (caller[0], name) in definitions:
                continue
            if not method and (caller[0] == key[0] or key[0] == root(caller[0])):
                results.extend((caller, m.start(), ["self"]) for m in callback.finditer(code))
                # Particle cases apply both builders from the chosen thread array.
                if root(key[0]).name == "typed_particles.rs" and "(base)" in code:
                    for m in re.finditer(r"\.(?:by|emission)\(base\)", code):
                        loops = re.findall(r"for base in (\w+)", code[:m.start()])
                        if not loops:
                            continue
                        builders = constants(caller[0]).get(loops[-1], constants(root(key[0])).get(loops[-1], ""))
                        if name in re.findall(r"\w+", builders):
                            results.append((caller, m.start(), ["self"]))
            if caller[0] != key[0] and not method and imported(caller[0], name):
                continue
            if name not in code:
                continue
            for call in pattern.finditer(code):
                if code.endswith("fn ", 0, call.start()):
                    continue
                args = arguments(code, call.end())
                if len(names) != len(args):
                    if any(n == name and m == method and k == len(args) for _, n, m, k in arities):
                        continue
                    raise ValueError(f"{caller[0]}: unexpected arguments to {name}: {args}")
                results.append((caller, call.start(), args))
        return results

    def resolve(key, evaluate, at, stack=()):
        name, params, body = functions[key]
        entries = subjects(key)
        if entries:
            previous = [(pos, addr) for pos, addr in entries if pos <= at]
            pos, addr = previous[-1] if previous else entries[0]
            end = next((p for p, _ in entries if p > pos), len(body))
            restored = set()
            for compare in re.finditer(r"\.compare_calls\s*\(", body[at:end]):
                arg, = arguments(body, at + compare.end())
                restored.update(values(key[0], arg, {}))
            for callee in evaluate({p: missing for p in params}):
                if callee not in restored:
                    yield addr, callee
            return
        if key in stack:
            raise ValueError(f"recursive helper {name}")
        method = params[:1] == ["self"]
        names = params[1:] if method else params
        found = False
        for caller, pos, args in sites(key):
            code = functions[caller][2]
            found = True

            def forward(outer):
                def bind(param, arg):
                    if param == "options":
                        def options():
                            if not re.fullmatch(r"\w+(?:::default\(\)|\s*\{.*\})", arg, re.S):
                                raise ValueError(f"unknown arena options {arg}")
                            if re.search(r"\.\.(?!\s*Default::default\(\))", arg):
                                raise ValueError(f"unknown arena options base {arg}")
                            if "in_place" not in arg:
                                return arg, None
                            match = re.search(r"\bin_place\s*:\s*Some\s*\(", arg)
                            if not match:
                                raise ValueError(f"unknown arena list {arg}")
                            item, = arguments(arg, match.end())
                            return arg, omitted(caller[0], code[:pos], item, outer)
                        return options
                    return lambda: values(caller[0], arg, outer)

                return evaluate({p: bind(p, a) for p, a in zip(names, args)})

            yield from resolve(caller, forward, pos, stack + (key,))
        if not found:
            raise ValueError(f"no calls found for helper {name}")

    seen = set()
    for key, (name, _, body) in functions.items():
        path, start = key
        if seeds is not None and path not in seeds:
            continue
        for call in re.finditer(r"\bignore_calls\s*\(", body):
            pos = start + call.start()
            seen.add((path, pos))
            line = files[path].count("\n", 0, pos) + 1
            if re.search(r"\bfn\s+\w+", body[:call.start()]):
                raise ValueError(f"{path}:{line}: unsupported function before ignore_calls")
            args = arguments(body, call.end())
            if len(args) != 1:
                raise ValueError(f"{path}:{line}: expected one ignore_calls argument")
            arg = args[0]

            def read(env):
                if name == "arena_diff" and arg != "without":
                    if re.search(r"trace_inline\s*:\s*true", env["options"]()[0]):
                        return []
                return omitted(path, body[:call.start()], arg, env)

            try:
                try:
                    fixed = read({p: missing for p in functions[key][1]})
                    yield from resolve(key, lambda _: fixed, call.start())
                except NeedArgument:
                    yield from resolve(key, read, call.start())
            except (ValueError, KeyError, TypeError, IndexError) as error:
                raise ValueError(f"{path}:{line}: {name} cannot resolve {arg}: {error}") from error

    for path, text in files.items():
        if seeds is not None and path not in seeds:
            continue
        for m in re.finditer(r"\bignore_calls\b", text):
            if (path, m.start()) not in seen:
                line = text.count("\n", 0, m.start()) + 1
                raise ValueError(f"{path}:{line}: unrecognised ignore_calls")


HARNESS = Path("crates/engine-core/src/typed/diff.rs")
def check_harness(path):
    # Only the existing field, constructor, setter, two reads and five harness
    # self-tests may mention these names. A new way to set the field needs review.
    allowed = {
        ("", "ignored_calls:Vec<u32>,"),
        ("new", "ignored_calls:Vec::new(),"),
        ("compare_calls", "self.ignored_calls.contains(addr),"),
        ("compare_calls", "self.ignored_calls.retain(|a|!addrs.contains(a));"),
        ("ignore_calls", "pubfnignore_calls(mutself,addrs:&[u32])->Diff{"),
        ("ignore_calls", "self.ignored_calls.extend_from_slice(addrs);"),
        ("run_case", ".filter(|addr|!logged.contains(addr)||self.ignored_calls.contains(addr))"),
        ("run_case", "&self.ignored_calls,"),
        ("ignored_callees_are_not_compared", ".ignore_calls(ignore)"),
        ("ignore_calls_takes_what_the_callee_calls_and_deeper_calls_on_both_sides",
         ".ignore_calls(&[CALLEE])"),
        ("ignore_calls_does_not_hide_a_callee_still_called", ".ignore_calls(&[CALLEE])"),
        ("translation_calls_plainly_compares_a_call_the_translation_logs",
         ".ignore_calls(&[CALLEE])"),
        ("ignore_calls_refuses_an_overridable_address",
         "let_=Diff::new(crate::entry!(0x0040_2000,f())).ignore_calls(&[0x00aa_4ee0]);"),
    } if path == HARNESS else set()
    function = ""
    for number, line in enumerate(source(path).splitlines(), 1):
        if line.startswith("pub struct Diff {"):
            function = ""
        if match := re.match(r"    (?:pub )?fn (\w+)", line):
            function = match[1]
        if not re.search(r"\bignored?_calls\b", line):
            continue
        key = function, "".join(line.split())
        if key not in allowed:
            raise ValueError(f"{path}:{number}: new use of the harness's ignored calls")
        allowed.remove(key)


def find():
    # Diff is gated by cfg(test) or engine-core/test-support. Include all workspace
    # crates, plus separate workspaces if they opt in. The harness tests itself
    # with invented addresses. nvinspect contains the finder's Rust fixtures.
    groups = defaultdict(set)
    includes = defaultdict(set)
    roots = [Path("crates"), Path("viewer")]
    for manifest in Path(".").glob("*/Cargo.toml"):
        if "test-support" in manifest.read_text(encoding="utf8"):
            roots.append(manifest.parent)
    for folder in roots:
        for path in folder.rglob("*.rs"):
            if Path("crates/nvinspect") in path.parents or "target" in path.parts:
                continue
            if path == HARNESS or HARNESS.with_suffix("") in path.parents:
                continue
            group = root(path) if TESTS in path.parents else Path(*path.parts[:2])
            groups[group].add(path)
            text = path.read_text(encoding="utf8")
            for rel in re.findall(r'#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]', text):
                target = (path.parent / rel).resolve().relative_to(Path.cwd())
                includes[target].add(group)
    for paths in groups.values():
        if not any(b"ignore_calls" in p.read_bytes() for p in paths):
            continue
        shared = set(paths)
        for path in paths:
            if b"ignore_calls" not in path.read_bytes():
                continue
            for group in includes[path]:
                shared.update(groups[group])
        yield from scan(sorted(shared), paths)
        source.cache_clear()
        constants.cache_clear()
    check_harness(HARNESS)



TABLE = Path("research/mod-support/in-place.tsv")
HEADER = "caller\tcallee\tcount\treason"


def read_table(text):
    header, *lines = text.splitlines()
    if header != HEADER:
        raise ValueError(f"{TABLE}: expected {HEADER}")
    result = {}
    for line in lines:
        caller, callee, count, reason = line.split("\t")
        key = int(caller, 16), int(callee, 16)
        if key in result or int(count) <= 0 or not reason.strip():
            raise ValueError(f"{TABLE}: duplicate pair, invalid count or missing reason: {line}")
        result[key] = int(count), reason
    return result


def compare(before, after, observed=False):
    for a, b in sorted(before.keys() | after.keys()):
        old, new = before[a, b], after[a, b]
        if observed and old != new:
            yield f"{a:08x} -> {b:08x}: replacement hits changed from {old} to {new}"
        elif not observed and new > old:
            yield (f"{a:08x} -> {b:08x}: ignored {new} times, allowed {old}. Restore the call "
                   f"or explain the increase in the reason column of {TABLE} for review.")


def hits(path):
    counts = Counter()
    for line in path.read_text().splitlines():
        caller, callee = line.split()
        counts[int(caller, 16), int(callee, 16)] += 1
    return counts


def main():
    if sys.argv[1:2] == ["--hits"]:
        before, after = map(Path, sys.argv[2:])
        errors = list(compare(hits(before), hits(after), observed=True))
    else:
        saved = read_table(TABLE.read_text())
        previous = Counter({pair: n for pair, (n, _) in saved.items()})
        actual = Counter(find())
        errors = list(compare(previous, actual))
        print(f"{len(actual)} caller/callee pairs, {sum(actual.values())} grants")
        if previous - actual and sys.argv[1:] != ["--shrink"]:
            errors.append("Remove unused permissions with python3 research/mod-support/permissions.py --shrink")
        if not errors and sys.argv[1:] == ["--shrink"]:
            lines = [HEADER]
            for (a, b), n in sorted(actual.items()):
                lines.append(f"{a:08x}\t{b:08x}\t{n}\t{saved[a, b][1]}")
            TABLE.write_text("\n".join(lines) + "\n")
    if errors:
        sys.exit("\n".join(errors))
    print("ok")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError) as error:
        sys.exit(f"{error}\nUse a literal entry and an inline slice or a unique constant. See docs/mod-support.md.")
