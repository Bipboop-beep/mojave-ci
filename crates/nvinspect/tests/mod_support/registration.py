"""Follow the engine's collectors from each provided family, without compiling it."""
from pathlib import Path
import re
import sys

from rust import IMPORT, imports, clean, end_group, ENTRY, MARK

TYPED = Path("crates/engine-typed/src")
CORE = Path("crates/engine-core/src")
FORMS = Path("crates/engine-fallout-forms/src")
PLATFORM = Path("crates/engine-platform/src")
ROOTS = [TYPED, CORE / "typed", FORMS]
TABLE = re.compile(r"\bfn (funcs|registrations)\s*\(\s*\)[^{]*\{")
CHILD = re.compile(r"\b([\w:]+)::(funcs|registrations)\s*\(\s*\)")
FAMILY = re.compile(r"\bpub static (\w+): (?:engine_core::typed::)?Family = (?:engine_core::typed::)?Family\s*\{([^}]+)\}")
REPLACEMENT = re.compile(r"^\s*// Platform: replaces ([\da-fA-F]{8})\b", re.M)


def module(path):
    return path.parent if path.name in ("lib.rs", "mod.rs") else path.with_suffix("")


def body(code, match):
    start = match.end() - 1
    return code[start:end_group(code, start)]


def collector(table):
    """Recognize the straight-line builders used by the families. Reject unknown operations."""
    table = re.sub(r"^\{(?:\s*use\s+[^;]+;)*", "{", table)
    pieces, pos = [], 0
    for entry in ENTRY.finditer(table):
        pieces.append(table[pos:entry.start()])
        pieces.append("E")
        pos = end_group(table, table.index("(", entry.start()))
    pieces.append(table[pos:])
    code = re.sub(r"\s+", "", CHILD.sub("C", "".join(pieces))[1:-1])
    code = code.removeprefix("useengine_core::entry;").removeprefix("typeD=NiPersistentSrcTextureRendererData;")
    code = re.sub(r"^(letmut\w+):Vec<\(u32,AbiFn\)>=", r"\1=", code)
    vec = r"vec!\[(?:(?:engine_core::|crate::)?E,?)+\]"
    start = rf"(?:C|{vec}|Vec::(?:new\(\)|with_capacity\(\d+\)))"
    extend = rf"(?P<v>\w+)={start};(?:(?P=v)\.(?:extend\((?:C|{vec})\)|push\(E\)|append\(&mutC\));)+(?P=v)"
    return re.fullmatch(rf"{vec}|\[C(?:,C)+,?\]\.concat\(\)|C(?:\.into_iter\(\)(?:\.chain\(C\))+\.collect\(\))?|letmut{extend}", code)


def collect(files):
    tables, roots, marked = {}, {}, {}
    errors = []
    definitions = {}
    owners = {}
    aliases = {}
    function = re.compile(r"\bfn (\w+)")
    for path, text in files.items():
        code = clean(text)

        children = [(m.end(), end_group(code, m.end()-1), m[1])
                    for m in re.finditer(r"\bmod (\w+)\s*\{", code)]
        for marker in MARK.finditer(text):
            address = int(marker[1], 16)
            if address in marked:
                errors.append(f"{path.as_posix()}: duplicate marker {address:08x}, also in {marked[address].as_posix()}")
            marked[address] = path
            owners[address] = module(path).joinpath(*(name for a,b,name in children if a <= marker.start() < b))
            definition = function.search(code, marker.end())
            if not definition:
                errors.append(f"{path.as_posix()}: restore the definition for {address:08x}")
            else:
                definitions[address] = definition[1]
        if not TABLE.search(text) and "Family {" not in text:
            continue
        code = code.split("#[cfg(test)]\nmod tests")[0]
        for name, fields in FAMILY.findall(code):
            if not re.search(r"\bfuncs\s*,", fields):
                errors.append(f"{path.as_posix()}: restore the funcs field of {name}")
            if "past_gate:" in fields:
                off = path.parent.name in {"bs_audio", "bs_core", "io_tasks"}
                main = path.parent.name in {"sky", "setup", "interface", "lights", "hud", "process"}
                if f"past_gate: {str(not off).lower()}" not in fields:
                    errors.append(f"{path.as_posix()}: review the default switch for {name}")
                if ("Threads::Main" in fields) != main:
                    errors.append(f"{path.as_posix()}: review the thread mode for {name}")
            roots[name] = module(path)
        for match in TABLE.finditer(code):
            owner = module(path)
            if code[code.rfind("\n", 0, match.start()) + 1:match.start()].startswith("    "):
                # Inline children (forms_016) have separate tables in the same source.
                children = re.findall(r"^\w*\s*mod (\w+)\s*\{", code[:match.start()], re.M)
                owner /= children[-1]
            aliases[owner] = {alias: full for tree in IMPORT.findall(code)
                              for full, alias in imports(tree)}
            tables[owner, match[1]] = body(code, match)

    reached = {}
    seen = set()

    def visit(family, key):
        if key in seen or key not in tables:
            errors.append(f"{family}: missing or repeated table {key[0].as_posix()}::{key[1]}")
            return
        seen.add(key)
        table = tables[key]
        if not collector(table):
            statement = next((part.strip() for part in table[1:-1].split(";")
                              if re.search(r"#|\b(?:if|return|for|let _|while)\b|\.\w+\(", part)
                              and not re.fullmatch(r"\w+\.extend\([\w:]+::funcs\(\)\)", part.strip())), table)
            errors.append(f"{key[0].as_posix()}: use unconditional entry! rows and extend each child table in full. Review {statement[:160]}")
        events = [*ENTRY.finditer(table), *CHILD.finditer(table)]
        for event in sorted(events, key=lambda match: match.start()):
            if event.re is ENTRY:
                addr, target = event.groups()
                address = int(addr, 16)
                if address in reached:
                    errors.append(f"{family}: {address:08x} collected twice")
                parts = target.split("::")
                original = parts[0]
                if original in aliases[key[0]]:
                    parts = list(aliases[key[0]][original]) + parts[1:]
                parts.pop()
                owner = key[0]
                if parts and parts[0] == "crate":
                    owner = Path(*owner.parts[:3])
                    parts.pop(0)
                while parts and parts[0] in ("super", "self"):
                    if parts.pop(0) == "super":
                        owner = owner.parent
                actual = owner.joinpath(*parts)
                if address in marked and actual != owners[address] and (
                        "::" in target or original in aliases[key[0]]):
                    errors.append(f"{key[0].as_posix()}: {address:08x} points at {target} in {actual.as_posix()}, expected {marked[address].as_posix()}")
                start = table.index("(", event.start())
                signature = table[event.end():end_group(table, start)]
                reached[address] = (family, target.split("::")[-1], "".join(signature.split()))
                continue
            child, name = event.groups()
            parent = key[0]
            parts = child.split("::")
            while parts[0] == "super":
                parts.pop(0)
                parent = parent.parent
            visit(family, (parent.joinpath(*parts), name))

    for family, path in roots.items():
        visit(family, (path, "funcs"))
    for address, name in definitions.items():
        if address in reached and reached[address][1] != name:
            errors.append(f"{marked[address].as_posix()}: register {name} at {address:08x}, "
                          f"found {reached[address][1]}")
    for address in sorted(marked.keys() - reached.keys()):
        errors.append(f"{marked[address].as_posix()}: {address:08x} missing from collected entries. "
                      "Restore the entry and extend the family table with the module's funcs().")
    for address in sorted(reached.keys() - marked.keys()):
        errors.append(f"{reached[address]}: restore the marker for {address:08x}")
    for path, name in tables.keys() - seen:
        # navmeshrender's local table duplicates the parent's live entries.
        if path != TYPED / "pathing/navmeshrender":
            errors.append(f"{path.as_posix()}::{name} is never collected. Extend the family table.")
    return reached, roots, errors


def matches_provider(code, expected):
    match = re.search(r"pub fn funcs\([^{}]*\)\s*\{", code)
    return match and body(code, match)[1:-1].split() == expected.split()


def provided(roots, read):
    listed = read(TYPED / "lib.rs")
    core = read(CORE / "typed/mod.rs")
    forms = read(FORMS / "units/mod.rs")
    assembly = read(Path("crates/engine/src/units/mod.rs")).split("assemble!(")[-1]
    for part in ["engine_typed", "engine_fallout_forms", "engine_platform"]:
        if part + "::units::funcs" not in assembly:
            yield f"Restore {part}::units::funcs in the engine's assemble! list"
    if not matches_provider(listed, """
        for family in crate::FAMILIES { engine_core::typed::provide(family); }
        engine_core::units::crt::fdiv::install(&crate::crt::fdiv::NATIVE);
        crate::render::stream::note_head_check();
    """):
        yield "Restore the unconditional provider loop and installs in engine-typed::units::funcs"
    if re.search(r"static FAMILIES:[^=]+=\s*\[[^;]*#\[", listed):
        yield "Remove conditional attributes from FAMILIES"
    for name, path in roots.items():
        if FORMS in path.parents:
            found = f"provide(&crate::{path.name}::{name})" in forms
        else:
            code = core if CORE in path.parents else listed
            table = re.search(r"static FAMILIES:.*?=\s*&?\[(.*?)\];", code, re.S)
            member = "main_unit" if path == TYPED / "main" else path.name
            found = table and re.search(rf"\b{member}::{name}\b", table[1])
        if not found:
            yield f"{path.as_posix()}: provide {name} in the crate's family list"


def unit_files(unit):
    """A core unit's file and its child modules. The tables stay in the first."""
    path = CORE / f"units/{unit}.rs"
    return [path, *sorted(path.with_suffix("").rglob("*.rs"))]


def platform(read):
    units = read(CORE / "units/mod.rs")
    host = read(Path("crates/host/src/game_file.rs"))
    if not matches_provider(units, "out.extend(crt::funcs()); out.extend(platform::funcs());"):
        yield "Restore both unconditional collections in engine-core::units::funcs"
    for unit in ["crt", "platform"]:
        path = CORE / f"units/{unit}.rs"
        raw = path.read_text(encoding="utf-8")
        code = clean(raw)
        if f"out.extend({unit}::funcs())" not in units:
            yield f"{path.as_posix()}: collect {unit}::funcs in engine-core"
        if "#[" in body(code, TABLE.search(code)):
            yield f"{path.as_posix()}: review conditional core entries"
        entries = {(int(a, 16), n) for a, n in ENTRY.findall(body(code, TABLE.search(code)))}
        marks = []
        for child in unit_files(unit):
            raw = child.read_text(encoding="utf-8")
            source = clean(raw)
            marks += [(child, int(mark[1], 16), re.search(r"\bfn (\w+)", source[mark.end():])[1])
                      for mark in REPLACEMENT.finditer(raw)]
        for child, addr, name in marks:
            if name in ("bsfile_seek", "bsfile_read_f"):
                # Memory files use a conditional registration and a host router over engine-bs.
                for where, src in [(path, code), ("host/game_file.rs", host)]:
                    route = re.search(rf"e\.register\(\s*0x{addr:08x},", src.replace("_", ""))
                    if not route or name.replace("_", "") not in body_call(src.replace("_", ""), route):
                        yield f"{where}: restore the memory-file route for {addr:08x} {name}"
            elif (addr, name) not in entries:
                yield f"{path.as_posix()}: restore entry! for {addr:08x} {name} of {child.as_posix()} in funcs()"


def body_call(code, match):
    start = code.index("(", match.start())
    return code[start:end_group(code, start)]


def sources():
    for folder in Path("crates").glob("*/src"):
        if folder in (CORE, TYPED, FORMS, PLATFORM):
            continue
        for path in folder.rglob("*.rs"):
            raw = path.read_text(encoding="utf-8")
            if MARK.search(raw) or REPLACEMENT.search(raw):
                raise ValueError(f"{path.as_posix()}: add the new marked crate to both registration checks")
    for root in ROOTS:
        for path in root.rglob("*.rs"):
            text = path.read_text(encoding="utf-8")
            if "Typed from" in text or (root == TYPED and ("Family {" in text or TABLE.search(text))):
                yield path, text


def layer(lib, platform, processor):
    for required, source in [("install_layer(&crate::LAYER)", lib),
                             ("out.extend(crate::layer_funcs())", lib),
                             ("imports: layer_imports", lib),
                             ("imports.extend((layer.imports)())", platform)]:
        if required not in source:
            yield f"Restore {required} so the engine installs the platform layer"
    table = re.search(r"fn layer_funcs\(\)[^{]*\{", lib)
    actual = sorted(int(a, 16) for a, _ in ENTRY.findall(body(lib, table))) if table else []
    expected = []
    for line in processor.splitlines():
        if line.startswith("// Platform: answers the processor at "):
            expected.extend(int(a, 16) for a in re.findall(r"\b[0-9a-f]{8}\b", line.split("(")[0]))
    if not expected or actual != sorted(expected):
        yield "Restore the marked processor addresses in engine-platform's layer_funcs()"


def import_rows():
    # DLL imports are keyed by (case-insensitive DLL, exact name or #ordinal).
    # A vtable method or a procedure found dynamically has no row in this table.
    table = set()
    for path, name in [(CORE / "units/platform.rs", "imports"), (PLATFORM / "lib.rs", "layer_imports")]:
        raw = path.read_text(encoding="utf-8")
        code = clean(raw)
        match = re.search(rf"fn {name}\(\)[^{{]*\{{", code)
        section = raw[match.end():end_group(code, match.end()-1)]
        conditions = re.findall(r"#\[cfg[^\]]*\]\s*\w*(?:\.extend)?", clean(section[:-1]))
        expected = ["#[cfg(not(windows))]imports.extend", "#[cfg(windows)]imports.extend"] if name == "layer_imports" else []
        if ["".join(c.split()) for c in conditions] != expected:
            yield f"{path.as_posix()}: review conditional imports"
        for row in re.finditer(r'\(\s*(k|"[^"]+"),\s*"([^"]+)"\s*,', section):
            dll = "kernel32.dll" if row[1] == "k" else row[1].strip('"').lower()
            table.add((dll, row[2]))
    for path in [*unit_files("platform"), *PLATFORM.rglob("*.rs")]:
        for line in path.read_text(encoding="utf-8").splitlines():
            mark = re.match(r"// Platform: replaces ([\w.]+) (\w+) \(import\b(.*)", line)
            if not mark:
                continue
            dll, name, suffix = mark.groups()
            if ordinal := re.search(r"ordinal (\d+)", suffix):
                name = "#" + ordinal[1]
            if (dll.lower(), name) not in table:
                yield f"{path.as_posix()}: restore {dll} {name} in imports or layer_imports"


def check():
    reached, roots, errors = collect(dict(sources()))
    def read(path):
        return clean(path.read_text(encoding="utf-8"))
    errors.extend(provided(roots, read))
    errors.extend(platform(read))
    errors.extend(layer(read(PLATFORM / "lib.rs"), read(CORE / "units/platform.rs"),
                        (PLATFORM / "d3d9.rs").read_text(encoding="utf-8")))
    errors.extend(import_rows())
    print(f"{len(reached)} addresses in {len(roots)} families")
    return errors


if __name__ == "__main__":
    problems = check()
    if problems:
        sys.exit("\n".join(problems))
