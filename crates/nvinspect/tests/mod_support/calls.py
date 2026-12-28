"""Resolve direct calls against definitions, independently of the files holding entries."""
from collections import Counter
from pathlib import Path
import re
import sys

from registration import CORE, MARK, REPLACEMENT, module
from rust import IMPORT, clean, imports, end_group

DEBTS = Path("research/mod-support/debts.tsv")
FUNCTION = re.compile(r"\bfn\s+(\w+)(?:<[^;{}]*?>)?\s*\(")
DISPATCH = re.compile(r"\b(?:entry|typed_call)!\s*[(\[{]\s*(?:[^,(){}]+,\s*)?(?:0x[\da-fA-F_]+|0|[A-Z_]\w*)\s*,\s*([\w:]+)\s*\(")


def location(path):
    parts = module(path).parts
    root = parts.index("src")
    return (parts[root - 1].replace("-", "_"), *parts[root + 1:])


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
        parts = parts[1:]
    while parts and parts[0] == "super":
        here, parts = here[:-1], parts[1:]
    return here + parts


MODULE = re.compile(r"\bmod (\w+)\s*\{")
TEST = re.compile(r"#\[\s*(?:test\s*|cfg\(\s*(?:all\([^\]]*?\b)?test\b[^\]]*)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:mod|fn) \w+[^;{]*\{")
PATH = re.compile(r"(?<![.\w:'])([a-zA-Z_]\w*(?:::\w+)*)(?![\w!]|::)")
PUBLIC = re.compile(r"\bpub(?:\([^)]*\))?\s+use\s+([^;]+);")
ROW = re.compile(r"\(\s*0x[\da-fA-F_]+,\s*([\w:]+)\s+as AbiFn\b")
CHOICE = re.compile(r"\([\w:]+,\s*0x[\da-fA-F_]+,\s*([\w:]+)\s*\)")
WORDS = re.compile(r"0x[\da-fA-F_]+\s*=>\s*(\w+)\(")


def modules(code):
    if "mod " not in code:
        return []
    return [(m.end(), end_group(code, m.end()-1), m[1]) for m in MODULE.finditer(code)]


def at(here, scopes, pos):
    return here + tuple(name for start, end, name in scopes if start <= pos < end)


def definitions(files):
    marked, exports = {}, []
    for path, text in files:
        if "Typed from" not in text and "Platform: replaces" not in text and "pub use" not in text and "pub(" not in text:
            continue
        here = location(path)
        # Read only declarations here. Bodies are masked in the parallel pass.
        code = clean(text) if "mod " in text and MODULE.search(text) else text
        scopes = modules(code)
        for pattern in (MARK, REPLACEMENT):
            if ("Typed from" if pattern is MARK else "Platform: replaces") not in text:
                continue
            for mark in pattern.finditer(text):
                fn = FUNCTION.search(code, mark.end())
                if fn:
                    marked[at(here, scopes, fn.start()) + (fn[1],)] = int(mark[1], 16)
        if "pub use" not in code and ") use " not in code:
            continue
        for item in PUBLIC.finditer(code):
            owner = at(here, scopes, item.start())
            for full, alias in imports(item[1]):
                exports.append((owner, alias, resolve(full, owner, {})))
    while True:
        size = len(marked)
        groups = {}
        for key, addr in marked.items():
            groups.setdefault(key[:-1], []).append((key[-1], addr))
        for owner, alias, target in exports:
            if alias == "*":
                for name, addr in groups.get(target[:-1], ()):
                    marked.setdefault(owner + (name,), addr)
            elif target in marked:
                marked.setdefault(owner + (alias,), marked[target])
        if size == len(marked):
            return marked.items()


def shadowed(code, start, pos, name):
    """Match bindings in the active blocks, excluding the initializer of a let."""
    before = code[start:pos]
    for nested in re.finditer(rf"\bfn\s+{name}\b", before):
        # In scope until the block around it closes. Its own body is balanced.
        depth = 0
        for char in re.findall("[{}]", before[nested.end():]):
            depth += 1 if char == "{" else -1
            if depth < 0:
                break
        else:
            return True
    if re.search(rf"\bSome\(\s*{name}\s*\)\s*=>[^,}}]*$", before):
        return True
    if re.search(rf"\blet\s+\w+\s*\{{[^}}]*\b{name}\b[^}}]*\}}\s*=[^;]*;[^}}]*$", before):
        return True
    pattern = rf"\b(let|for)\s+([^;={{}}]*?\b{name}\b[^;={{}}]*?)(?:=(?!=|>)|\bin\b)|\|[\w ,:&()<>-]*\b{name}\b[\w ,:&()<>-]*\|"
    for binding in re.finditer(pattern, before):
        tail = before[binding.end():]
        if binding[1] == "let" and ";" not in tail and not before[:binding.start()].rstrip().endswith("if"):
            continue
        if binding[1] == "for" or not binding[1] or before[:binding.start()].rstrip().endswith("if"):
            if tail.startswith(" ") and "{" not in tail and ";" in tail:
                continue
            if "{" in tail:
                tail = tail[tail.index("{")+1:]
        depth = 0
        for char in re.findall("[{}]", tail):
            depth += 1 if char == "{" else -1
            if depth < 0:
                break
        if depth >= 0:
            return True
    return False


def findings(path, text, marked):
    short = SHORT or {k[-1] for k in marked}
    code = clean(text)
    for cfg in reversed(list(TEST.finditer(code)) if "#[" in code else []):
        end = end_group(code, cfg.end()-1)
        code = code[:cfg.start()] + "\n" * code.count("\n", cfg.start(), end) + code[end:]
    code = re.sub(r"\br#(?=\w)", "", code)
    code = re.sub(r"[ \t]*::[ \t]*", "::", code) if " ::" in code or ":: " in code else code
    scopes = modules(code)
    here = location(path)
    direct = set()
    local_dispatch = "macro_rules! typed_call" in code
    for macro, rows in [("call_one_of", CHOICE), ("by_words", WORDS)]:
        if macro not in code:
            continue
        if macro == "by_words":
            definition = re.search(r"macro_rules!\s+by_words\s*\{", code)
            if not definition or "typed_call!" not in code[definition.end():end_group(code, definition.end()-1)]:
                continue
        for m in re.finditer(rf"\b{macro}!\s*[(\[{{]", code):
            direct.update(r.start(1) for r in rows.finditer(code, m.end(), end_group(code, m.end()-1)))
    functions = []
    for m in FUNCTION.finditer(code):
        direct.add(m.start(1))
        brace = re.compile("[;{]").search(code, end_group(code, m.end()-1))
        if brace and brace[0] == "{":
            functions.append((m.start(), end_group(code, brace.start()), m[1], brace.start()))
    functions.reverse()
    def owner(pos):
        return next((fn for fn in functions if fn[0] <= pos < fn[1]), (-1,len(code),"-",0))
    for dispatch in DISPATCH.finditer(code) if "!" in code else ():
        if dispatch[0].startswith("entry!"):
            caller = owner(dispatch.start())[2]
            # open_memory_file installs the two BSFile handlers directly into the engine.
            if (path == CORE / "units/platform.rs" and caller == "open_memory_file"
                    and dispatch[1] in ("bsfile_seek", "bsfile_read_f")
                    and re.search(r"e\.register\(\s*0x[\da-f_]+,\s*$", code[:dispatch.start()])):
                direct.add(dispatch.start(1))
            if caller not in ("funcs", "registrations"):
                continue
        elif local_dispatch:
            continue
        direct.add(dispatch.start(1))
    names, globs = {}, {}
    for item in IMPORT.finditer(code) if "use " in code else ():
        key = at(here, scopes, item.start()), owner(item.start())[0]
        for full, alias in imports(item[1]):
            if alias == "*":
                globs.setdefault(key, []).append(resolve(full[:-1], key[0], {}))
            else:
                names.setdefault(key, {})[alias] = full
    local = {fn[2] for fn in functions}
    masked = IMPORT.sub(lambda m: " " * len(m[0]), code) if names or globs else code
    aliases = {key for group in names.values() for key in group}
    for m in PATH.finditer(masked):
        spelling = m[1]
        if m.start() in direct or spelling in KEYWORDS:
            continue
        if "::" not in spelling and spelling not in short and spelling not in aliases:
            continue
        if re.match(r"\s*(?::(?!:)|=(?![=>]))", code[m.end():m.end()+24]):
            continue
        mod = at(here, scopes, m.start())
        start, end, caller, brace = owner(m.start())
        parts = tuple(spelling.split("::"))
        lookup = names.get((mod, start), {})
        if parts[0] not in lookup:
            lookup = names.get((mod, -1), {})
        options = [resolve(parts, mod, lookup)]
        if len(parts)==1 and spelling not in lookup and spelling not in local:
            for scope in {start,-1}:
                options.extend(prefix + parts for prefix in globs.get((mod,scope), ()))
        for option in options:
            if option not in marked:
                continue
            if caller in ("funcs","registrations") and any(r.start(1)==m.start() for r in ROW.finditer(code, max(0,m.start()-30),end)):
                continue
            if len(parts)==1 and start>=0:
                prefix = code[max(brace,m.start()-160):m.start()]
                if re.search(r"\bSome\(\s*$", prefix) and re.match(r"\s*\)\s*=>", code[m.end():]):
                    continue
                if re.search(r"\blet\s+\w+\s*\{[^}]*$|\|&?\([\w, ]*$", prefix):
                    continue
                if re.search(r"(?:\b(?:for|let)\s+(?:Some)?(?:\([\w ,(]*)?|\blet _ =\s*|\|[\w ,]*)$",code[max(0,m.start()-80):m.start()]) and not code[m.end():m.end()+1] == "(":
                    continue
                if re.search(rf"\b{spelling}\s*:(?!:)", code[start:brace]) or shadowed(code, brace, m.start(), spelling):
                    continue
            # Dispatch here would call the router again.
            if path == Path("crates/host/src/game_file.rs") and caller=="open_bs_file" and option[-1] in ("bsfile_seek","bsfile_read_f"):
                continue
            if path==CORE/"units/crt/allocation.rs" and caller=="realloc" and code[brace:m.start()].rstrip().endswith("e.mem.write(new, &bytes);"):
                caller="realloc (after copy)"
            if start<0:
                constants = re.findall(r"\b(?:const|static) (\w+)", code[:m.start()])
                caller = constants[-1] if constants else "-"
            yield code.count("\n",0,m.start())+1, caller, f"{marked[option]:08x}", spelling
            break


KEYWORDS = set("fn pub mut let if else match self return as for in true false const struct static impl u32 i32 f32 u8 u16 e".split())
SHORT = set()


def init(marked):
    global MARKED, SHORT
    MARKED = marked
    SHORT = {key[-1] for key in marked}


def inspect(path):
    text = path.read_text(encoding="utf-8")
    return [((path.as_posix(), caller, addr), f"{path.as_posix()}:{line}: {caller} calls {name} ({addr}) plainly")
            for line, caller, addr, name in findings(path,text,MARKED)]


def scan():
    from multiprocessing import Pool
    files = []
    for root in [p/"src" for p in Path("crates").glob("engine*")] + [Path("crates/host/src"),Path("viewer/src")]:
        for path in root.rglob("*.rs"):
            text = path.read_text(encoding="utf-8")
            if root in (CORE,Path("crates/engine-typed/src")) or any(token in text for token in (
                    "Typed from", "engine_typed", "engine_core::units", "units::crt", "units::platform",
                    "typed::", "engine_core::{", "engine_core::typed")):
                files.append((path,text))
    marked = dict(definitions(files))
    with Pool(4, init, (marked,)) as pool:
        for rows in pool.imap(inspect, [path for path,_ in files], 8):
            yield from rows


def check():
    debts = Counter()
    for table in (DEBTS, DEBTS.with_name("shared-work.tsv")):
        debts.update(read_debts(table))
    for key, message in scan():
        if debts[key]:
            debts[key] -= 1
        else:
            yield message + (". If the original calls it here, use typed_call! or e.call. "
                             "If not, share an unmarked helper (docs/mod-support.md).")
    for key, count in debts.items():
        if count:
            yield f"Remove the repaired call {key} from debts.tsv or shared-work.tsv"


def read_debts(table):
    for line in table.read_text(encoding="utf-8").splitlines()[1:]:
        path, caller, callee, reason = line.split("\t")
        if (caller == "fdiv_registers") != reason.startswith("SKIP: "):
            raise ValueError(f"{table.as_posix()}: mark only the fdiv_registers table jumps SKIP")
        if not reason.strip():
            raise ValueError(f"{table.as_posix()}: explain the existing call")
        yield path, caller, callee


if __name__ == "__main__":
    errors = list(check())
    if errors:
        sys.exit("\n".join(errors))
    print("No new plain calls")
