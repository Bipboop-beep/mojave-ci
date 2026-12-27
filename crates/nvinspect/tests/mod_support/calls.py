"""Resolve direct calls against definitions, independently of the files holding entries."""
from collections import Counter
from pathlib import Path
import re
import sys

from registration import CORE, MARK, REPLACEMENT, module, sources
from rust import IMPORT, clean, imports, end_group

DEBTS = Path("research/mod-support/debts.tsv")
FUNCTION = re.compile(r"\bfn\s+(\w+)(?:<[^;{}]*?>)?\s*\(")
CALL = re.compile(r"(?<![.\w:])((?:\w+::)*\w+)(?:::[<][^;{}()]*?>)?\s*\(")
BIND = re.compile(r"\blet\s+(?:mut\s+)?(\w+)\s*(?::[^=;]+)?=\s*([\w:]+)\s*;")
DISPATCH = re.compile(r"\b(?:entry|typed_call)!\s*[(\[{]\s*(?:[^,(){}]+,\s*)?(?:0x[\da-fA-F_]+|0)\s*,\s*([\w:]+)\s*\(")


def location(path):
    parts = module(path).parts
    root = parts.index("src")
    return (parts[root - 1].replace("-", "_"), *parts[root + 1:])


def definitions(files):
    for path, text in files:
        code = clean(text)
        for pattern in (MARK, REPLACEMENT):
            for mark in pattern.finditer(text):
                name = FUNCTION.search(code, mark.end())[1]
                yield (*location(path), name), int(mark[1], 16)


def resolve(parts, here, names):
    if parts[0] in names:
        parts = names[parts[0]] + parts[1:]
    if parts[0] == "crate":
        return here[:1] + parts[1:]
    if parts[:2] == ("engine", "engine_typed"):
        return ("engine_typed",) + parts[2:]
    if parts[0].startswith("engine_"):
        return parts
    if parts[:2] == ("engine", "units"):
        return ("engine_core",) + parts[1:]
    if parts[0] == "self":
        return here + parts[1:]
    while parts and parts[0] == "super":
        here, parts = here[:-1], parts[1:]
    return here + parts


def findings(path, text, marked):
    # Test fixtures call their subject directly. They are never in a player's call path.
    code = clean(text)
    for cfg in reversed(list(re.finditer(r"#\[cfg\(test\)\]\s*(?:#\[test\]\s*)?(?:pub )?(?:mod|fn) \w+[^;{]*\{", code))):
        end = end_group(code, cfg.end() - 1)
        code = code[:cfg.start()] + "\n" * code.count("\n", cfg.start(), end) + code[end:]
    here = location(path)
    names, globs = {}, []
    for tree in IMPORT.findall(code):
        for full, alias in imports(tree):
            if alias == "*":
                globs.append(resolve(full[:-1], here, {}))
            else:
                names[alias] = full
    locals_ = set(FUNCTION.findall(code))
    for fn in FUNCTION.finditer(code):
        start = fn.end() - 1
        args_end = end_group(code, start)
        brace = re.compile(r"[;{]").search(code, args_end)
        if not brace or brace[0] != "{":
            continue
        end = end_group(code, brace.start())
        callbacks = set(re.findall(r"\b(\w+)\s*:(?!:)", code[start:args_end]))
        # Closure bindings can shadow a marked name (for instance the shader's render).
        closures = {m[1]: m.start() for m in re.compile(
            r"\blet\s+(?:mut\s+)?(\w+)\s*=\s*(?:move\s*)?\|").finditer(code, brace.end(), end)}
        indirect = {m.start(1) for m in DISPATCH.finditer(code, brace.end(), end)}
        bindings = iter(BIND.finditer(code, brace.end(), end))
        binding = next(bindings, None)
        aliases = {}
        for call in CALL.finditer(code, brace.end(), end):
            while binding and binding.end() <= call.start():
                value = binding[2]
                aliases[binding[1]] = aliases.get(value, value)
                binding = next(bindings, None)
            if (call.start() in indirect or call[1] in callbacks
                    or closures.get(call[1], end) < call.start()):
                continue
            spelling = aliases.get(call[1], call[1])
            parts = tuple(spelling.split("::"))
            target = resolve(parts, here, names)
            options = [target]
            if len(parts) == 1 and spelling not in names and spelling not in locals_:
                options.extend(prefix + parts for prefix in globs)
            for option in options:
                if option not in marked:
                    continue
                addr = marked[option]
                # These are the host's implementations of the two memory-file overrides.
                # Dispatching to the same address here would recurse into the router.
                if (path == Path("crates/host/src/game_file.rs")
                        and fn[1] == "open_bs_file" and option[-1] in ("bsfile_seek", "bsfile_read_f")):
                    continue
                line = code.count("\n", 0, call.start()) + 1
                caller = fn[1]
                # Distinguish the old-block cleanup from the zero-size branch. A debt
                # for the former must never grant the latter a free pass.
                if (path == CORE / "units/crt.rs" and caller == "realloc" and option[-1] == "free"
                        and code[brace.end():call.start()].rstrip().endswith("e.mem.write(new, &bytes);")):
                    caller = "realloc (after copy)"
                yield line, caller, f"{addr:08x}", spelling


def scan():
    files = list(sources())
    files.extend((path, path.read_text()) for path in (CORE / "units").glob("*.rs"))
    marked = dict(definitions(files))
    roots = [p / "src" for p in Path("crates").glob("engine*")] + [Path("crates/host/src"), Path("viewer/src")]
    for root in roots:
        for path in root.rglob("*.rs"):
            text = path.read_text()
            if not (root in (CORE, Path("crates/host/src"), Path("viewer/src"))
                    or "Typed from" in text or "Platform: replaces" in text
                    or "engine_typed" in text or "engine_core" in text or "units::crt" in text
                    or "units::platform" in text or "typed::" in text or "engine-typed" in str(path)):
                continue
            for line, caller, addr, name in findings(path, text, marked):
                yield (str(path), caller, addr), f"{path}:{line}: {caller} calls {name} ({addr}) plainly"


def check():
    debts = Counter()
    for line in DEBTS.read_text().splitlines()[1:]:
        path, caller, callee, reason = line.split("\t")
        if not reason.strip():
            yield f"{DEBTS}: explain the existing call"
        debts[path, caller, callee] += 1
    for key, message in scan():
        if debts[key]:
            debts[key] -= 1
        else:
            yield message + ". Use typed_call! or e.call so a mod's replacement runs."
    for key, count in debts.items():
        if count:
            yield f"{DEBTS}: remove the repaired call {key}"


if __name__ == "__main__":
    errors = list(check())
    if errors:
        sys.exit("\n".join(errors))
    print("No new plain calls")
