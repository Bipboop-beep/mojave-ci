//! Compare the lists used at startup with the sources. A translation at the same address
//! would make is_registered alone pass even if the entire typed family went missing.
use engine::Engine;
use std::{collections::BTreeSet, fs, path::Path};

type Addresses = BTreeSet<u32>;

fn sources(path: &Path, visit: &mut impl FnMut(&str)) {
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            sources(&entry.unwrap().path(), visit);
        }
    } else if path.extension().is_some_and(|ext| ext == "rs") {
        visit(&fs::read_to_string(path).unwrap());
    }
}

fn compare(label: &str, expected: &Addresses, actual: &Addresses) {
    assert!(
        expected == actual && !expected.is_empty(),
        "{label}: restore the marker and collect its table. Missing {:08x?}, unexpected {:08x?}",
        expected.difference(actual),
        actual.difference(expected)
    );
    println!("{label}: {} addresses", expected.len());
}

#[test]
fn startup_collects_the_marked_addresses() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut typed = Addresses::new();
    let mut core = Addresses::new();
    let mut files = Addresses::new();
    let mut processor = Addresses::new();
    for dir in [
        "engine-typed",
        "engine-core",
        "engine-fallout-forms",
        "engine-platform",
    ] {
        sources(&crates.join(dir).join("src"), &mut |text| {
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                let line = line.trim_start();
                if let Some(mark) = line.strip_prefix("// Typed from ") {
                    assert!(
                        typed.insert(u32::from_str_radix(&mark[..8], 16).unwrap()),
                        "{mark} twice"
                    );
                } else if let Some(mark) =
                    line.strip_prefix("// Platform: answers the processor at ")
                {
                    for word in mark
                        .split('(')
                        .next()
                        .unwrap()
                        .split_whitespace()
                        .filter(|w| *w != "and")
                    {
                        processor.insert(u32::from_str_radix(word, 16).unwrap());
                    }
                } else if dir == "engine-core" {
                    let Some(mark) = line
                        .strip_prefix("// Platform: replaces ")
                        .or_else(|| line.strip_prefix("// Translated from "))
                    else {
                        continue;
                    };
                    let Ok(addr) = u32::from_str_radix(mark.split_whitespace().next().unwrap(), 16)
                    else {
                        continue;
                    }; // DLL names and descriptions have no exe address.
                    let header = lines.clone().find(|l| l.contains("fn ")).unwrap();
                    if header.contains("fn bsfile_") {
                        // The host routes memory files over the BS translations after startup.
                        files.insert(addr);
                    } else if !header.contains("fn trandisp1(") && !header.contains("fn trandisp2(")
                    {
                        // These two private x87 fragments take a live Dispatch, with no ABI entry.
                        core.insert(addr);
                    }
                }
            }
        });
    }
    let engine = Engine::new();
    let mut collected = Addresses::new();
    let families = engine::typed::all_families();
    let mut gated: Vec<_> = families
        .iter()
        .filter(|f| !f.past_gate)
        .map(|f| f.name)
        .collect();
    gated.sort_unstable();
    assert_eq!(
        gated,
        ["bs_audio", "bs_core", "io_tasks"],
        "review the families disabled by default"
    );
    let mut enabled = Engine::new_untyped_for_test();
    let names = families
        .iter()
        .map(|f| f.name)
        .collect::<Vec<_>>()
        .join(",");
    enabled.typed_apply_for_test(&families, &names);
    for family in families {
        for (addr, _) in (family.funcs)() {
            assert!(collected.insert(addr), "{addr:08x} twice");
            assert!(
                enabled.typed_direct(family.id, addr)
                    && (!family.past_gate || engine.typed_direct(family.id, addr)),
                "{addr:08x} missing from {}. NV_TYPED={:?}",
                family.name,
                std::env::var_os("NV_TYPED")
            );
        }
    }
    compare("typed families", &typed, &collected);
    for (name, expected, provide) in [
        (
            "core",
            core,
            engine_core::units::funcs as fn(&mut Vec<(u32, engine::AbiFn)>),
        ),
        ("platform", processor, engine_platform::units::funcs),
    ] {
        let mut entries = Vec::new();
        provide(&mut entries);
        let actual = entries.into_iter().map(|(addr, _)| addr).collect();
        compare(name, &expected, &actual);
        for addr in expected {
            assert!(engine.is_registered(addr), "{addr:08x} missing at startup");
        }
    }
    for addr in files {
        assert!(
            engine.is_registered(addr),
            "{addr:08x} needs its BSFile translation"
        );
    }
}
