"""Small sources for each guard. Run from the repository root."""
from collections import Counter
from pathlib import Path
import runpy
import re
import tempfile
import unittest

import calls
import registration as reg

move = runpy.run_path("scripts/check-move")
permissions = runpy.run_path("research/mod-support/permissions.py")
rules = runpy.run_path("scripts/check")
FAMILY = reg.TYPED / "example/mod.rs"
FILE = FAMILY.with_name("child.rs")
PARENT = "pub static SAMPLE: Family = Family { funcs, };\nfn funcs() { all.extend(child::funcs()); }"
CHILD = "// Typed from 00400001\npub fn free(e: &mut Engine) {}\n"
TABLE = "pub fn funcs() { vec![entry!(0x0040_0001, free())] }\n"


def trace_errors(text):
    examples = re.findall(r"^.*NV_TRACE_LIST=.*NV_TRACE_OUT=.*$", text, re.M)
    if not examples or any("NV_TYPED=all" not in example for example in examples):
        yield "Set NV_TYPED=all in the route example so tracing keeps the normal families."


class Registration(unittest.TestCase):
    def test_trace_example(self):
        self.assertTrue(list(trace_errors("NV_TRACE_LIST=a NV_TRACE_OUT=b")))
        self.assertFalse(list(trace_errors(Path("research/nv-trace/README.md").read_text())))

    def test_platform_marker(self):
        code = "// Platform: replaces 00ed0cdf (allocator)\npub fn allocate() {}"
        path = reg.CORE / "units/crt.rs"
        marked = dict(calls.definitions([(path, code)]))
        self.assertTrue(list(calls.findings(path, code + "\nfn f() { allocate(); }", marked)))
        self.assertFalse(list(calls.findings(path, code + "\nfn f() { e.call(0x00ed0cdf, &[]); }", marked)))


    def test_distinct_cleanup(self):
        path = reg.CORE / "units/crt.rs"
        marked = {("engine_core", "units", "crt", "free"): 1}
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
                  "for family in crate::FAMILIES { engine_core::typed::provide(family); }"
                  "assemble!(engine_typed::units::funcs,engine_fallout_forms::units::funcs,"
                  "engine_platform::units::funcs);")
        roots = {"SAMPLE": FAMILY.parent}
        self.assertFalse(list(reg.provided(roots, lambda _: source)))
        for missing in ("SAMPLE", "provide", "engine_typed"):
            self.assertTrue(list(reg.provided(roots, lambda _: source.replace(missing, ""))))

    def test_removal(self):
        for kind in ("Typed from", "Platform: replaces"):
            line = f"// {kind} 00400001"
            changes = rules["marker_changes"]
            self.assertEqual(changes("-" + line)[kind, "00400001"], 1)
            self.assertFalse(+changes(f"-{line}\n+  {line}"))


class Calls(unittest.TestCase):
    def check(self, code, path=FAMILY):
        return list(calls.findings(path, code, dict(calls.definitions([(FILE, CHILD)]))))

    def test_bare_calls_ignore_table_location(self):
        for table in ("", TABLE):
            self.assertTrue(self.check(CHILD + table + "fn f() { free(e); }", FILE))
            self.assertFalse(self.check(CHILD + table + "fn f(free: impl FnOnce()) { free(); }", FILE))
            self.assertFalse(self.check(CHILD + table + "fn f() { let free = || {}; free(); }", FILE))

    def test_paths_and_bindings(self):
        for body in ("child::free(e)", "let f = child::free; f(e)",
                     "use self::child::free as f; f(e)", "use self::child as c; c::free(e)",
                     "use self::child::*; free(e)", "let f = child::free; let g = f; g(e)"):
            self.assertTrue(self.check("fn helper() {" + body + "}"), body)
        for body in ("other::free(e)", "callback(child::free)", "obj.free(e)",
                     "typed_call!(FAMILY, 0x00400001, child::free(e))", "e.call(0x00400001, &[])",
                     "entry!(0, child::free())", "/* child::free(e) */"):
            self.assertFalse(self.check("fn helper() {" + body + "}"), body)
        self.assertFalse(self.check("#[cfg(test)]\n#[test]\nfn f() { child::free(e); }"))

    def test_memory_file_router(self):
        path = Path("crates/host/src/game_file.rs")
        marked = {("engine_core", "units", "platform", "bsfile_seek"): 1}
        code = "fn open_bs_file() { engine_core::units::platform::bsfile_seek(e); }"
        self.assertFalse(list(calls.findings(path, code, marked)))
        self.assertTrue(list(calls.findings(path, code.replace("open_bs_file", "caller"), marked)))


class Grants(unittest.TestCase):
    def test_permissions(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "case.rs"
            path.write_text("""
fn shared(d: Diff) -> Diff { d.ignore_calls(&[0x00400002, 0x00400003]) }
fn cases() {
    Diff::new(entry!(0x00400001, first())).with(shared).compare_calls(&[0x00400003]);
    Diff::new(entry!(0x00400004, second())).ignore_calls(&[0x00400002, 0x00400002]);
}
""")
            self.assertEqual(Counter(permissions["scan"]([path])),
                             {(0x400001, 0x400002): 1, (0x400004, 0x400002): 2})

    def test_filtered_duplicates(self):
        before = "let list = in_place_but(&[0x01, 0x02, 0x02], 0x01);"
        self.assertEqual(permissions["omitted"](FILE, before, "&list", {}), [2, 2])

    def test_counts(self):
        compare = permissions["compare"]
        one, two = Counter({(1, 2): 1}), Counter({(1, 2): 2})
        self.assertFalse(list(compare(two, one)))
        self.assertTrue(list(compare(one, two)))
        self.assertTrue(list(compare(two, one, True)))
        self.assertTrue(list(compare(one, Counter({(3, 2): 1}))))
        with self.assertRaises(ValueError):
            permissions["read_table"](permissions["HEADER"] + "\n1\t2\t1\t")


class Moves(unittest.TestCase):
    def test_plan(self):
        raw = CHILD.encode()
        plan = move["header"](FILE, raw) + "\ntyped\tfree\t1\t2\t00400001\tnew"
        prose = "### new\n- 00400001 free"
        self.assertTrue(move["validate"](FILE, raw, plan, prose))
        for changed, text in [(raw + b"\n", prose), (raw, prose.replace("new", "wrong"))]:
            with self.assertRaises(ValueError):
                move["validate"](FILE, changed, plan, text)

    def test_items(self):
        def items(text):
            return Counter(move["items"](FILE, text, {"free": {"child", "new"}}))
        for source in (CHILD, "static X: u32 = 1;\n", "struct X(u32);\n",
                       "#[test]\nfn t() { assert!(true); }\n"):
            self.assertNotEqual(items(source), items(source + source))
        self.assertNotEqual(items(CHILD), items(CHILD.replace("00400001", "00400002")))
        self.assertNotEqual(items('fn f() { a("a"); }'), items('fn f() { a("b"); }'))
        self.assertEqual(items("pub fn f() { child::free(e); }"), items("fn f() { new::free(e); }"))
        self.assertNotEqual(items("fn f() { a(1); }"), items("fn f() { a(2); }"))


if __name__ == "__main__":
    unittest.main()
