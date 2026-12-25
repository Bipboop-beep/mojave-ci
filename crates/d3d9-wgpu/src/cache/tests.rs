//! Tests for `cache`.

use super::*;

#[test]
fn the_envelope_takes_back_only_what_it_wrote() {
    let data: Vec<u8> = (0..1000u32).map(|i| (i * 7) as u8).collect();
    let lineage = Lineage {
        carried: 2,
        fresh: 777,
    };
    let file = wrap(&data, hash(&data), lineage);
    assert_eq!(
        unwrap(&file),
        Ok(Unwrapped {
            data: &data[..],
            hash: hash(&data),
            lineage
        })
    );
    // Truncated, altered, foreign, empty, another version, a header cut short.
    assert!(unwrap(&file[..file.len() - 1]).is_err());
    let mut altered = file.clone();
    altered[HEADER + 10] ^= 1;
    assert!(unwrap(&altered).is_err());
    assert!(unwrap(b"WGPUPLCH and the rest of something else").is_err());
    assert!(unwrap(&[]).is_err());
    for version in [1u8, 4] {
        let mut other = file.clone();
        other[8] = version;
        assert!(unwrap(&other).is_err(), "version {version}");
    }
    assert!(unwrap(&file[..HEADER - 1]).is_err());
    // A file written before the lineage (version 2): never carried, its fresh size its own.
    let mut before = Vec::new();
    before.extend_from_slice(MAGIC);
    before.extend_from_slice(&2u32.to_le_bytes());
    before.extend_from_slice(&(data.len() as u64).to_le_bytes());
    before.extend_from_slice(&hash(&data).to_le_bytes());
    before.extend_from_slice(&data);
    assert_eq!(
        unwrap(&before),
        Ok(Unwrapped {
            data: &data[..],
            hash: hash(&data),
            lineage: Lineage {
                carried: 0,
                fresh: 1000
            }
        })
    );
}

/// A previous build's cache is carried while it was carried fewer than three builds in a row
/// and is at most twice the size its line started at.
#[test]
fn a_cache_is_carried_three_builds_in_a_row_at_most_and_to_twice_its_start() {
    let line = |carried, fresh| Lineage { carried, fresh };
    assert!(carry(10, line(0, 10)));
    assert!(carry(20, line(2, 10)), "twice its start, carried twice");
    assert!(!carry(20, line(3, 10)), "carried three times in a row");
    assert!(!carry(21, line(0, 10)), "over twice its start");
    assert!(!carry(1, line(0, 0)), "a line that never wrote anything");
    assert_eq!(CARRIES, 3);
}

#[test]
fn the_envelope_hash_is_fnv_1a() {
    // FNV-1a 64's published values: the file format does not move with the map hasher.
    assert_eq!(hash(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(hash(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(hash(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn a_replaced_file_is_whole_and_leaves_no_temporary() {
    // Beside the test binary (the build's own folder), not the user's temporary folder.
    let exe = std::env::current_exe().unwrap();
    let dir = exe
        .parent()
        .unwrap()
        .join(format!("d3d9-wgpu-cache-{}", std::process::id()));
    let path = dir.join("c.bin");
    write_replacing(&path, b"first").unwrap();
    write_replacing(&path, b"second").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"second");
    // A "folder" that is a file: an error to log, not a panic; a target that is a folder:
    // the rename fails, and no temporary is left either way.
    assert!(write_replacing(&path.join("c.bin"), b"x").is_err());
    std::fs::create_dir_all(dir.join("d.bin")).unwrap();
    assert!(write_replacing(&dir.join("d.bin"), b"x").is_err());
    let left: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let mut left = left;
    left.sort();
    assert_eq!(
        left,
        vec!["c.bin".to_string(), "d.bin".to_string()],
        "{left:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Only this port's own stale temporaries go: an old `STEM.PID-N.tmp` of a named stem. Another
/// program's `.tmp` in a shared folder stays, so do a young one of ours (a write in progress)
/// and the files themselves.
#[test]
fn only_our_own_stale_temporaries_are_removed() {
    let exe = std::env::current_exe().unwrap();
    let dir = exe
        .parent()
        .unwrap()
        .join(format!("d3d9-wgpu-temps-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(1200);
    let names = [
        ("pipelines.4242-0.tmp", true, false),
        (
            "wgpu_pipeline_cache_vulkan_4318_10137.77-3.tmp",
            true,
            false,
        ),
        ("pipelines.4242-1.tmp", false, true),
        ("foreign.tmp", true, true),
        ("other.4242-0.tmp", true, true),
        ("pipelines.tmp", true, true),
        ("pipelines.4242.tmp", true, true),
        ("pipelines.x-0.tmp", true, true),
        ("pipelines.txt", true, true),
    ];
    for (name, aged, _) in names {
        let f = std::fs::File::create(dir.join(name)).unwrap();
        if aged {
            f.set_modified(old).unwrap();
        }
    }
    remove_stale_temporaries(
        &dir,
        &["pipelines", "wgpu_pipeline_cache_vulkan_4318_10137"],
    );
    for (name, _, stays) in names {
        assert_eq!(dir.join(name).exists(), stays, "{name}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The sources' fingerprint is sixteen hex digits, and a build's cache file name carries its
/// first eight: another build of the converter or the layouts names another file, so its
/// first start is cold.
#[test]
fn the_cache_file_name_carries_the_sources_fingerprint() {
    assert_eq!(SOURCES.len(), 16, "{SOURCES}");
    assert!(SOURCES.bytes().all(|b| b.is_ascii_hexdigit()), "{SOURCES}");
    // Something was hashed (not FNV-1a's offset basis).
    assert_ne!(SOURCES, format!("{:016x}", crate::fingerprint::EMPTY));
    assert_eq!(
        cache_stem("wgpu_pipeline_cache_vulkan_4318_12120", SOURCES),
        format!("wgpu_pipeline_cache_vulkan_4318_12120-{}", &SOURCES[..8])
    );
}

/// The fingerprint follows the files: a changed byte, an added file and a renamed file each
/// change it; the same files in another folder give the same value.
#[test]
fn the_fingerprint_follows_the_sources() {
    use crate::fingerprint::{files_under, fingerprint};
    let exe = std::env::current_exe().unwrap();
    let base = exe
        .parent()
        .unwrap()
        .join(format!("d3d9-wgpu-fp-{}", std::process::id()));
    let tree = |root: &Path, files: &[(&str, &str)]| {
        let _ = std::fs::remove_dir_all(root);
        for (name, text) in files {
            let p = root.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let mut all = Vec::new();
        files_under(root, &mut all);
        fingerprint(root, &all)
    };
    let a = base.join("a");
    let b = base.join("b");
    let one = [
        ("src/sm/wgsl.rs", "fn a() {}"),
        ("src/device.rs", "fn b() {}"),
    ];
    let first = tree(&a, &one);
    assert_eq!(tree(&b, &one), first, "the same files elsewhere");
    let changed = [
        ("src/sm/wgsl.rs", "fn a() { }"),
        ("src/device.rs", "fn b() {}"),
    ];
    assert_ne!(tree(&a, &changed), first, "a changed byte");
    let added = [
        ("src/sm/wgsl.rs", "fn a() {}"),
        ("src/device.rs", "fn b() {}"),
        ("src/new.rs", ""),
    ];
    assert_ne!(tree(&a, &added), first, "an added file");
    let renamed = [
        ("src/sm/wgsl2.rs", "fn a() {}"),
        ("src/device.rs", "fn b() {}"),
    ];
    assert_ne!(tree(&a, &renamed), first, "a renamed file");
    std::fs::remove_dir_all(&base).unwrap();
}

/// Only this adapter's cache files of other builds go: the one without a fingerprint and
/// those with another; the current one, another adapter's, a file renamed aside, the
/// pipeline list and other names stay.
#[test]
fn other_builds_cache_files_are_removed() {
    let exe = std::env::current_exe().unwrap();
    let dir = exe
        .parent()
        .unwrap()
        .join(format!("d3d9-wgpu-builds-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let adapter = "wgpu_pipeline_cache_vulkan_4318_12120";
    let current = format!("{adapter}-0123abcd");
    let names = [
        (format!("{adapter}.bin"), false),
        (format!("{adapter}-89abcdef.bin"), false),
        (format!("{current}.bin"), true),
        (
            "wgpu_pipeline_cache_vulkan_4318_10137-89abcdef.bin".to_string(),
            true,
        ),
        (format!("{adapter}.bin.before-nov12d"), true),
        (format!("{adapter}-short.bin"), true),
        ("pipelines.txt".to_string(), true),
        // An earlier build's unfinished write, old: removed; the current build's: kept (left
        // to remove_stale_temporaries).
        (format!("{adapter}-89abcdef.77-3.tmp"), false),
        (format!("{adapter}.77-4.tmp"), false),
        (format!("{current}.77-5.tmp"), true),
    ];
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(1200);
    for (name, _) in &names {
        let f = std::fs::File::create(dir.join(name)).unwrap();
        f.set_modified(old).unwrap();
    }
    remove_other_builds(&dir, adapter, &current);
    for (name, stays) in &names {
        assert_eq!(dir.join(name).exists(), *stays, "{name}");
    }
    // Not a wgpu key: nothing is touched.
    remove_other_builds(&dir, "pipelines", "x");
    assert!(dir.join("pipelines.txt").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The file a new build starts from: this adapter's newest earlier-build file (with or without
/// a fingerprint) at most the cap's size; never the current build's, another adapter's, a
/// file renamed aside, the pipeline list, or one over the cap (even the newest).
#[test]
fn a_new_build_starts_from_this_adapters_newest_earlier_file_under_the_cap() {
    let exe = std::env::current_exe().unwrap();
    let dir = exe
        .parent()
        .unwrap()
        .join(format!("d3d9-wgpu-previous-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let adapter = "wgpu_pipeline_cache_vulkan_4318_12120";
    let current = format!("{adapter}-0123abcd");
    let now = std::time::SystemTime::now();
    let ago = |s: u64| now - std::time::Duration::from_secs(s);
    // (name, size, age in seconds)
    let files = [
        (format!("{adapter}.bin"), 10, 900),
        (format!("{adapter}-11111111.bin"), 10, 600),
        (format!("{adapter}-22222222.bin"), 10, 300),
        (format!("{current}.bin"), 10, 10),
        (
            "wgpu_pipeline_cache_vulkan_4318_10137-33333333.bin".into(),
            10,
            10,
        ),
        (format!("{adapter}-44444444.bin.bak"), 10, 10),
        (format!("{adapter}-short.bin"), 10, 10),
        ("pipelines.txt".to_string(), 10, 10),
    ];
    for (name, size, age) in &files {
        let f = std::fs::File::create(dir.join(name)).unwrap();
        f.set_len(*size).unwrap();
        f.set_modified(ago(*age)).unwrap();
    }
    let found = |cap| {
        previous_build(&dir, adapter, &current, cap)
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
    };
    assert_eq!(found(10), Some(format!("{adapter}-22222222.bin")));
    // The newest over the cap: the next newest under it.
    let big = std::fs::File::create(dir.join(format!("{adapter}-55555555.bin"))).unwrap();
    big.set_len(11).unwrap();
    big.set_modified(ago(5)).unwrap();
    assert_eq!(found(10), Some(format!("{adapter}-22222222.bin")));
    assert_eq!(found(11), Some(format!("{adapter}-55555555.bin")));
    // None under the cap; none at all; not a wgpu key.
    assert_eq!(found(9), None);
    assert_eq!(previous_build(&dir, "pipelines", "x", u64::MAX), None);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(found(u64::MAX), None, "no folder");
}

/// A Vulkan device with a pipeline cache (none: the test is skipped).
fn vulkan() -> Option<(wgpu::Device, wgpu::AdapterInfo)> {
    crate::device::keep_drivers_for_tests();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = crate::device::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .ok()?;
    if !adapter.features().contains(wgpu::Features::PIPELINE_CACHE) {
        return None;
    }
    let (device, _) = crate::device::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: wgpu::Features::PIPELINE_CACHE,
        ..Default::default()
    }))
    .ok()?;
    Some((device, adapter.get_info()))
}

/// A pipeline made with `file`'s cache, then its file written at once.
fn make_and_save(device: &wgpu::Device, file: &mut PipelineCacheFile, n: u32) {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            format!(
                "@group(0) @binding(0) var<storage, read_write> b: array<u32>;\n\
                 @compute @workgroup_size(1) fn main() {{ b[0] = {n}u; }}"
            )
            .into(),
        ),
    });
    let _ = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: Some(&file.cache),
    });
    file.touched(1);
    file.save_if_due(1, true);
}

/// On a Vulkan device, through the real cache: a build's first start reads the previous
/// build's file as its start (not warm, carried) and keeps it until its own is written, then
/// removes it; its next start reads its own (warm). A previous file over the cap is not carried
/// and goes at once, so does one that is not a cache file of this port; the start is then a
/// new, empty cache as before.
#[test]
fn a_new_build_starts_from_the_previous_builds_file_and_removes_it_after_its_first_write() {
    let Some((device, info)) = vulkan() else {
        eprintln!("no Vulkan adapter with a pipeline cache: the test is skipped");
        return;
    };
    let exe = std::env::current_exe().unwrap();
    let dir = exe
        .parent()
        .unwrap()
        .join(format!("d3d9-wgpu-carry-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let adapter = wgpu::util::pipeline_cache_key(&info).expect("Vulkan names a file");
    let file = |fp: &str| dir.join(format!("{}.bin", cache_stem(&adapter, fp)));
    let (one, two, three) = ("1111111111111111", "2222222222222222", "3333333333333333");
    // The first build: nothing to start from.
    let mut first = PipelineCacheFile::open_with(&device, &info, &dir, one, CARRY_MAX).unwrap();
    assert!(!first.warm && !first.carried, "{}", first.note);
    make_and_save(&device, &mut first, 1);
    assert!(file(one).exists());
    // The next build: carried from the first, whose file stays until the second's is written.
    let mut second = PipelineCacheFile::open_with(&device, &info, &dir, two, CARRY_MAX).unwrap();
    assert!(second.carried && !second.warm, "{}", second.note);
    assert!(
        second.note.contains(&format!("{}-11111111.bin", adapter)),
        "{}",
        second.note
    );
    assert!(
        file(one).exists(),
        "kept until the new build's file is written"
    );
    make_and_save(&device, &mut second, 2);
    assert!(file(two).exists());
    assert!(!file(one).exists(), "removed after the first write");
    // Its next start: its own file, warm.
    let again = PipelineCacheFile::open_with(&device, &info, &dir, two, CARRY_MAX).unwrap();
    assert!(again.warm && !again.carried, "{}", again.note);
    // A previous build's file over the cap: not carried, removed at once.
    let over = PipelineCacheFile::open_with(&device, &info, &dir, three, 1).unwrap();
    assert!(!over.warm && !over.carried, "{}", over.note);
    assert!(!file(two).exists(), "over the cap: removed");
    // One that is not a cache file of this port: said, not carried, removed.
    std::fs::write(file("4444444444444444"), b"not a cache").unwrap();
    let other =
        PipelineCacheFile::open_with(&device, &info, &dir, "5555555555555555", CARRY_MAX).unwrap();
    assert!(!other.warm && !other.carried, "{}", other.note);
    assert!(
        other
            .note
            .contains("not a pipeline cache file of this port"),
        "{}",
        other.note
    );
    assert!(!file("4444444444444444").exists());
    drop((first, second, again, over, other));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The lineage written into the file at `path` (its own envelope read back).
fn lineage_of(path: &Path) -> Lineage {
    let bytes = std::fs::read(path).expect("the file");
    unwrap(&bytes).expect("an envelope of ours").lineage
}

/// On a Vulkan device, through the real cache: a line of builds carries the cache three builds
/// in a row (each file says how often, and the size its line started at, the empty start's own
/// size), and the fourth new build starts empty, removing the old file, as does a new build
/// after a file grown past twice its line's start.
#[test]
fn a_line_of_builds_carries_the_cache_three_times_then_starts_empty() {
    let Some((device, info)) = vulkan() else {
        eprintln!("no Vulkan adapter with a pipeline cache: the test is skipped");
        return;
    };
    let exe = std::env::current_exe().unwrap();
    let dir = exe
        .parent()
        .unwrap()
        .join(format!("d3d9-wgpu-line-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let adapter = wgpu::util::pipeline_cache_key(&info).expect("Vulkan names a file");
    let file = |fp: &str| dir.join(format!("{}.bin", cache_stem(&adapter, fp)));
    let builds = ["1", "2", "3", "4", "5"].map(|d| d.repeat(16));
    let mut kept = Vec::new();
    let mut fresh = 0;
    for (n, fp) in builds.iter().enumerate() {
        let mut f = PipelineCacheFile::open_with(&device, &info, &dir, fp, CARRY_MAX).unwrap();
        let carried = n > 0 && n < 4;
        assert_eq!(f.carried, carried, "build {n}: {}", f.note);
        assert!(!f.warm, "build {n}: {}", f.note);
        // The first build's session makes ten pipelines, each later build one new one: what a
        // later build adds stays well under its line's start, so the count rule ends the line.
        let made = if n == 0 {
            100..110
        } else {
            n as u32..n as u32 + 1
        };
        for k in made {
            make_and_save(&device, &mut f, k);
        }
        let lineage = lineage_of(&file(fp));
        let want = if carried { n as u32 } else { 0 };
        assert_eq!(lineage.carried, want, "build {n}");
        if n == 0 {
            fresh = lineage.fresh;
            assert_eq!(
                fresh,
                std::fs::metadata(file(fp)).unwrap().len() - HEADER as u64,
                "an empty start's own size"
            );
        } else if carried {
            assert_eq!(lineage.fresh, fresh, "build {n}: the line's start kept");
        }
        if n == 3 {
            // The carry rule is for a previous build's file only: this build's own file,
            // carried three times in a row, is read again (warm) by its next start.
            let again = PipelineCacheFile::open_with(&device, &info, &dir, fp, CARRY_MAX).unwrap();
            assert!(again.warm && !again.carried, "{}", again.note);
            kept.push(again);
        }
        if n == 4 {
            assert!(f.note.contains("carried 3 times in a row"), "{}", f.note);
            assert!(!file(&builds[3]).exists(), "the old file removed at once");
        }
        kept.push(f);
    }
    // A previous build's file grown past twice its line's start (the bytes no driver needs,
    // since the rule is read before they go to the driver): not carried.
    let big = vec![7u8; 1000];
    let grown = Lineage {
        carried: 1,
        fresh: 400,
    };
    let six = "6".repeat(16);
    std::fs::write(file(&six), wrap(&big, hash(&big), grown)).unwrap();
    let after =
        PipelineCacheFile::open_with(&device, &info, &dir, &"7".repeat(16), CARRY_MAX).unwrap();
    assert!(!after.carried && !after.warm, "{}", after.note);
    assert!(
        after.note.contains("its line started at: not carried"),
        "{}",
        after.note
    );
    assert!(!file(&six).exists());
    drop((kept, after));
    std::fs::remove_dir_all(&dir).unwrap();
}
