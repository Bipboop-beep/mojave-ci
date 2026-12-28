"""Small sources for each guard. Run from the repository root."""
from collections import Counter
from pathlib import Path, PureWindowsPath
import runpy
import re
import sys
import tempfile
import unittest
from unittest.mock import patch

import calls
import registration as reg

move = runpy.run_path("scripts/check-move")
permissions = runpy.run_path("research/mod-support/permissions.py")
rules = runpy.run_path("scripts/check")
FAMILY = reg.TYPED / "example/mod.rs"
FILE = FAMILY.with_name("child.rs")
PARENT = "pub static SAMPLE: Family = Family { funcs, };\nfn funcs() { let mut all = Vec::new(); all.extend(child::funcs()); all }"
CHILD = "// Typed from 00400001\npub fn free(e: &mut Engine) {}\n"
TABLE = "pub fn funcs() { vec![entry!(0x0040_0001, free())] }\n"


def trace_errors(text):
    examples = re.findall(r"^.*NV_TRACE_LIST=.*NV_TRACE_OUT=.*$", text, re.M)
    if not examples or any("NV_TYPED=all" not in example for example in examples):
        yield "Set NV_TYPED=all in the route example so tracing keeps the normal families."


class Registration(unittest.TestCase):
    def test_trace_example(self):
        self.assertTrue(list(trace_errors("NV_TRACE_LIST=a NV_TRACE_OUT=b")))
        self.assertFalse(list(trace_errors(Path("research/nv-trace/README.md").read_text(encoding="utf-8"))))

    def test_platform_marker(self):
        code = "// Platform: replaces 00ed0cdf (allocator)\npub fn allocate() {}"
        path = reg.CORE / "units/crt.rs"
        marked = dict(calls.definitions([(path, code)]))
        self.assertTrue(list(calls.findings(path, code + "\nfn f() { allocate(); }", marked)))
        self.assertFalse(list(calls.findings(path, code + "\nfn f() { e.call(0x00ed0cdf, &[]); }", marked)))


    def test_distinct_cleanup(self):
        path = reg.CORE / "units/crt/allocation.rs"
        marked = {("engine_core", "units", "crt", "allocation", "free"): 1}
        code = "fn realloc() { free(e, block); e.mem.write(new, &bytes); free(e, block); }"
        self.assertEqual([r[1] for r in calls.findings(path, code, marked)],
                         ["realloc", "realloc (after copy)"])

    def test_platform_layer(self):
        lib = ("install_layer(&crate::LAYER); out.extend(crate::layer_funcs()); "
               "imports: layer_imports, fn layer_funcs() { vec![entry!(0x00400000, id())] }")
        platform = "imports.extend((layer.imports)());"
        processor = "// Platform: answers the processor at 00400000 (from 00400010)"
        self.assertFalse(list(reg.layer(lib, platform, processor)))
        for missing in ("00400000", "install_layer", "layer_imports", "extend"):
            self.assertTrue(list(reg.layer(lib.replace(missing, ""), platform, processor)))
        self.assertTrue(list(reg.layer(lib, "", processor)))

    def test_core_children(self):
        # A split leaves the tables in crt.rs and platform.rs and moves the marked functions.
        def read(path):
            return reg.clean(path.read_text(encoding="utf-8"))
        original = Path.read_text
        def without(name, row):
            def text(path, **kwargs):
                found = original(path, **kwargs)
                if path != reg.CORE / f"units/{name}.rs":
                    return found
                self.assertEqual(len(re.findall(row, found)), 1, row)
                return re.sub(row, "", found)
            return patch.object(Path, "read_text", text)
        self.assertFalse([*reg.platform(read), *reg.import_rows()])
        for name, row in [("crt", r"entry!\(0x00ecd291, free\(Ptr\)\),"),
                          ("platform", r'"HeapAlloc"(?=,\s*entry!)'),
                          ("platform", r'"GetProcAddress"(?=,\s*entry!)')]:
            with without(name, row):
                self.assertTrue([*reg.platform(read), *reg.import_rows()], row)

    def test_collection(self):
        def check(parent=PARENT, child=CHILD + TABLE):
            return reg.collect({FAMILY: parent, FILE: child})[2]
        self.assertFalse(check())
        self.assertTrue(check(PARENT.replace("all.extend(child::funcs());", "")))
        self.assertTrue(check(child=CHILD))
        self.assertTrue(check(child=CHILD + TABLE.replace("free", "other")))
        self.assertTrue(check(child=TABLE))
        self.assertTrue(check(child=CHILD + TABLE.replace("0040", "0050")))
        self.assertTrue(check(PARENT.replace("funcs,", "other,")))
        self.assertTrue(check(PARENT.replace("all.extend", "all.extend(child::funcs()); all.extend")))

    def test_provider(self):
        source = ("static FAMILIES: [&Family; 1] = [&crate::example::SAMPLE];"
                  "pub fn funcs() { for family in crate::FAMILIES { engine_core::typed::provide(family); }"
                  " engine_core::units::crt::fdiv::install(&crate::crt::fdiv::NATIVE);"
                  " crate::render::stream::note_head_check(); }"
                  "assemble!(engine_typed::units::funcs,engine_fallout_forms::units::funcs,"
                  "engine_platform::units::funcs);")
        roots = {"SAMPLE": FAMILY.parent}
        self.assertFalse(list(reg.provided(roots, lambda _: source)))
        for missing in ("SAMPLE", "provide", "engine_typed"):
            self.assertTrue(list(reg.provided(roots, lambda _: source.replace(missing, ""))))

    def test_removal(self):
        for kind in ("Typed from", "Platform: replaces"):
            line = f"// {kind} 00400001"
            changes = rules["markers"]
            self.assertEqual(changes(line)[kind, "00400001"], 1)
            self.assertEqual(changes("// crates/*/src\n" + line + "\n// crates/*/tests"), changes(line))
            self.assertFalse(changes(f"/*\n{line}\n*/"))


class Calls(unittest.TestCase):
    def check(self, code, path=FAMILY):
        return list(calls.findings(path, code, dict(calls.definitions([(FILE, CHILD)]))))

    def test_bare_calls_ignore_table_location(self):
        for table in ("", TABLE):
            self.assertTrue(self.check(CHILD + table + "fn f() { free(e); }", FILE))
            self.assertFalse(self.check(CHILD + table + "fn f(free: impl FnOnce()) { free(); }", FILE))
            self.assertFalse(self.check(CHILD + table + "fn f() { let free = || {}; free(); }", FILE))

    def test_paths_and_bindings(self):
        for body in ("entry!(0, child::free())", "child::free(e)", "let f = child::free; f(e)",
                     "use self::child::free as f; f(e)", "use self::child as c; c::free(e)",
                     "use self::child::*; free(e)", "let f = child::free; let g = f; g(e)"):
            self.assertTrue(self.check("fn helper() {" + body + "}"), body)
        for body in ("other::free(e)", "obj.free(e)",
                     "typed_call!(FAMILY, 0x00400001, child::free(e))", "e.call(0x00400001, &[])",
                     "/* child::free(e) */"):
            self.assertFalse(self.check("fn helper() {" + body + "}"), body)
        self.assertFalse(self.check("#[cfg(test)]\n#[test]\nfn f() { child::free(e); }"))

    def test_memory_file_router(self):
        path = Path("crates/host/src/game_file.rs")
        marked = {("engine_core", "units", "platform", "bsfile_seek"): 1}
        code = "fn open_bs_file() { engine_core::units::platform::bsfile_seek(e); }"
        self.assertFalse(list(calls.findings(path, code, marked)))
        self.assertTrue(list(calls.findings(path, code.replace("open_bs_file", "caller"), marked)))


    def test_function_values(self):
        for body in ("(child::free)(e)", "static F: fn() = child::free;", "const F: fn() = child::free;",
                     "for f in [child::free] { f(e); }", "let f = if x {child::free} else {other};",
                     "let (f, _) = (child::free, 0);", "let f = child::free as fn();",
                     "go!(child::free)", "callback(child::free)", "Ops { f: child::free }",
                     "Some([child::free][0])", "let Some(f) = Some(child::free) else {return};"):
            self.assertTrue(self.check("fn helper() {" + body + "}"), body)
        self.assertTrue(self.check("mod inner { use super::child::free; fn t() { free(e); } }"))
        alias = "pub use self::child::free as other;"
        marked = dict(calls.definitions([(FILE, CHILD), (FAMILY, alias)]))
        self.assertTrue(list(calls.findings(FILE, "fn t() { super::other(e); }", marked)))

    def test_shadows(self):
        for body in ("for free in hooks { free(e); }", "if let Some(free) = hook { free(e); }",
                     "let f = |free: fn(u32) -> u32| free(1);", "fn free() {} free();"):
            self.assertFalse(self.check("use self::child::free; fn t() {" + body + "}"), body)
        for cfg in ("#[test]", "#[cfg(test)] #[allow(dead_code)]", "#[cfg(all(test, debug_assertions))]"):
            self.assertFalse(self.check(cfg + " pub(crate) fn t() { child::free(e); }"))
        self.assertTrue(self.check("fn t() { by_words! {0x00400001 => child::free()} }".replace("child::",""), FILE))

    def test_bindings(self):
        for body in ("match hook { Some(free) => free(e), None => {} }",
                     "v.iter().map(|&(free, b)| free + b).sum()",
                     "let Ops { free, .. } = o; free"):
            self.assertFalse(self.check("fn t() {" + body + "}", FILE))

    def test_windows(self):
        path = PureWindowsPath(r"crates\engine-typed\src\example\child.rs")
        self.assertEqual(calls.location(path), calls.location(FILE))
        self.assertEqual(path.as_posix(), FILE.as_posix())


class Observations(unittest.TestCase):
    def test_merge(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "case.tsv"
            path.write_text("00400001\t00400002\t1\n"*2, encoding="utf-8")
            old = {("other", "00400002", "00400003"): ("4", "a", "b", "keep this reason")}
            rows = list(permissions["merge"](path.parent, {}, old, {"other"}, "recorded before repair"))
            self.assertEqual(rows[0], "# partial case other")
            self.assertEqual(rows[-1], "other\t00400002\t00400003\t4\ta\tb\tkeep this reason")
            self.assertEqual(rows[2], "case\t00400001\t00400002\t1\t-\t-\trecorded before repair")


class Moves(unittest.TestCase):
    def test_typed_only(self):
        for args in ([], ["--plan", "missing.tsv"], ["--plan", "missing.tsv", "--head", "HEAD"]):
            with patch.object(sys, "argv", ["check-move", "HEAD", "crates/engine-core/src/mem.rs", *args]):
                with self.assertRaisesRegex(ValueError, "engine-typed only"):
                    move["main"]()

    def split(self, old, parent, child, name, item=None):
        target = FILE.with_suffix("") / (name + ".rs")
        files = {("base", FILE): old, ("head", FILE): parent, ("head", target): child}
        def git(command, *args):
            if command == "diff":
                return f"{FILE.as_posix()}\0{target.as_posix()}\0".encode()
            if command == "ls-tree":
                return (args[0], args[-1]) in files
            commit, path = args[0].split(":", 1)
            return files[commit, Path(path)].encode()
        plan = [(*row, "child::" + name if row[1] == (item or name) else "stays")
                for row in move["inventory"](old.encode())]
        with patch.dict(move["check"].__globals__, git=git, family_table=lambda *_: []):
            move["check"]("base", "head", FILE, plan)

    def test_inline_tests(self):
        parent = "use super::*;\n#[cfg(test)]\nmod tests"
        body = "use super::*;\n#[test]\nfn works() { run(); }\n"
        old = parent + " {\n" + body + "}\n"
        self.split(old, parent + ";\n", body, "tests")
        with self.assertRaisesRegex(ValueError, "glob import"):
            self.split(old, "#[cfg(test)]\nmod tests;\n", body, "tests")
        for changed in (body.replace("super", "crate"), body.replace("run()", "other()")):
            with self.assertRaises(ValueError):
                self.split(old, parent + ";\n", changed, "tests")

    def test_visibility(self):
        old = "const LIMIT: u32 = 1;\npub(super) fn kept() {}\n"
        parent = "mod lists;\npub(super) fn kept() {}\n"
        child = "const LIMIT: u32 = 1;\n"
        self.split(old, parent, child, "lists", "LIMIT")
        with self.assertRaises(ValueError) as error:
            self.split(old, parent.replace("pub(super)", "pub"), "pub(crate) " + child, "lists", "LIMIT")
        self.assertIn("LIMIT: private -> pub(crate)", str(error.exception))
        self.assertIn("kept: pub(super) -> pub", str(error.exception))
        self.assertIn("commit of its own", str(error.exception))

        variants = "#[cfg(unix)]\nfn f() {}\n#[cfg(windows)]\npub fn f() {}\n"
        with self.assertRaisesRegex(ValueError, "f: private -> pub"):
            self.split(old + variants, parent + variants.replace("fn f", "pub fn f", 1),
                       child, "lists", "LIMIT")

    def test_folder(self):
        nested = FILE.with_suffix("") / "projection.rs"
        self.assertEqual(move["absolute"](nested, ("super", "copy_point")),
                         ("crate", "example", "child", "copy_point"))
        self.assertEqual(move["absolute"](FILE, ("super", "super", "crt")),
                         ("crate", "crt"))
        moved = {"free": {("crate", "example", "child"), ("crate", "example", "child", "projection")}}
        self.assertEqual(move["tokens"]("crate::example::child::free()", moved, FILE),
                         move["tokens"]("crate::example::child::projection::free()", moved, FILE))

    def test_plan(self):
        raw = CHILD.encode()
        plan = move["header"](FILE, raw) + "\ntyped\tfree\t1\t2\t00400001\tnew"
        prose = "### new\n- 00400001 free"
        self.assertTrue(move["validate"](FILE, raw, plan, prose))
        for changed, text in [(raw + b"\n", prose), (raw, prose.replace("new", "wrong"))]:
            with self.assertRaises(ValueError):
                move["validate"](FILE, changed, plan, text)

    def test_items(self):
        moved = {"free": {("crate", "example", "child"), ("crate", "example", "new")}}
        def items(text):
            return Counter(move["items"](FILE, text, moved))
        for source in (CHILD, "static X: u32 = 1;\n", "struct X(u32);\n",
                       "#[test]\nfn t() { assert!(true); }\n"):
            self.assertNotEqual(items(source), items(source + source))
        self.assertNotEqual(items(CHILD), items(CHILD.replace("00400001", "00400002")))
        self.assertNotEqual(items('fn f() { a("a"); }'), items('fn f() { a("b"); }'))
        self.assertEqual(items("pub fn f() { super::child::free(e); }"), items("fn f() { super::new::free(e); }"))
        self.assertNotEqual(items("fn f() { a(1); }"), items("fn f() { a(2); }"))
        # rustfmt drops the last comma when a call fits on one line again.
        self.assertEqual(items("fn f() {\n a(\n 1,\n 2,\n );\n}"), items("fn f() { a(1, 2); }"))
        self.assertNotEqual(items("fn f() { let t = (1,); }"), items("fn f() { let t = (1); }"))

    def test_engine_tests(self):
        moved = {"free": {("crate", "example", "child"), ("crate", "example", "new")}}
        def items(use, call):
            text = f"{use}\nfn t() {{ {call}(e); }}\n"
            return Counter(move["items"](Path("crates/engine/tests/typed_example.rs"), text, moved))
        old = items("use engine_typed::example::child;", "child::free")
        for use, call in [("use engine_typed::example::new;", "new::free"),
                          ("use engine_typed::example;", "example::new::free"),
                          ("", "engine_typed::example::new::free")]:
            self.assertEqual(old, items(use, call), call)
        for use, call in [("use engine_typed::other as new;", "new::free"),
                          ("use engine_typed::example::new;", "new::other")]:
            self.assertNotEqual(old, items(use, call), call)


if __name__ == "__main__":
    unittest.main()
