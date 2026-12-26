//! Opt-in: the game's own interpreter on the player's real compiled quest
//! scripts. Every `SCPT` record of `FalloutNV.esm` whose header marks a
//! quest script runs once the way the quest entry `0060d4d0` runs it:
//! `Script::Run` with no reference and the quest's locals
//! (→ `ScriptRunManager::Run` → `ScriptRunner::Run` → `EvaluateLine` and
//! `CExpression::Eval`), so its `GameMode` block (and any
//! other block whose BEGIN handler accepts the frame) executes.
//!
//! Each run creates a script without an owner quest and reads its header,
//! bytecode, references and variables from the plugin. The probe constructs
//! referenced forms by type and registers their IDs. For directly referenced
//! placed objects it reads the base form ID and for quests the objective
//! indices. Both use script links and variable declarations from the plugin.
//! No other quest scripts run during setup.
//! This measures interpreter coverage with generated forms and fresh locals.
//!
//! Needs the player's installation (nothing from it is stored or
//! committed; the report goes to the terminal):
//!
//! ```text
//! NV_DATA="C:\...\Fallout New Vegas\Data" cargo test -p engine --release \
//!     --test real_scda -- --ignored --nocapture
//! ```
//!
//! `NV_SCRIPT=<editor id>` runs one script; with `NV_SCRIPT_TRACE=<n>` it
//! also prints the last n calls of the run.

#[path = "support/exe_startup.rs"]
mod exe_startup;

use engine::Engine;
use esm::{FormId, FourCC, Plugin, Record};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The exe's form-type table: 0x79 entries of 12 bytes, +4 the record
/// signature's text.
const FORM_TYPE_TABLE: u32 = 0x0118_7000;
const FORM_TYPE_COUNT: u32 = 0x79;
const CREATE_FORM_OF_TYPE: u32 = 0x0046_5110;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const EVALUATE_LINE: u32 = 0x005e_1550;
const LOG: u32 = 0x005b_5e40;
const PLAYER: u32 = 0x011d_ea3c;

/// How one script's run ended.
enum Outcome {
    /// No line reached EvaluateLine (e.g. Script::Run skips data sizes <= 4).
    NoLines,
    /// Evaluated at least one line without a failure or diagnostic.
    Completed,
    /// The interpreter logged a message (log format address).
    Logged(u32),
    /// Stopped in an untranslated function.
    Open(u32),
    /// Any other stop (unmapped memory, a divide error, ...).
    Other(String),
}

struct Run {
    name: String,
    outcome: Outcome,
    lines: u32,
    /// The opcode of the line being evaluated when it stopped.
    last_command: i32,
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else {
        "panic".to_string()
    }
}

fn classify(text: &str) -> Outcome {
    if let Some(rest) = text.strip_prefix("open function ") {
        if let Ok(address) = u32::from_str_radix(&rest[..8], 16) {
            return Outcome::Open(address);
        }
    }
    Outcome::Other(text.lines().next().unwrap_or("").to_string())
}

/// The allocator startup the Phase 2 probes run before any form exists.
fn start_allocator(e: &mut Engine) {
    let holder = e.call(0x0040_1000, &[8]).u32();
    let allocator = e.call(0x0040_1000, &[4]).u32();
    let allocator = e.call(0x00aa_2230, &[allocator]).u32();
    let holder = e.call(0x00aa_21d0, &[holder, allocator]).u32();
    e.mem.set_u32(0x011f_6118, holder);
    e.call(0x00aa_2020, &[]);
}

/// The form type of a record signature, from the exe's own table.
fn form_types(e: &Engine) -> HashMap<[u8; 4], u32> {
    let mut types = HashMap::new();
    for index in 0..FORM_TYPE_COUNT {
        let text = e.mem.u32(FORM_TYPE_TABLE + index * 12 + 4);
        let name = e.mem.cstr(text);
        if let Ok(signature) = <[u8; 4]>::try_from(name.as_slice()) {
            types.entry(signature).or_insert(index);
        }
    }
    types
}

/// A `BSSimpleList` of `items` starting with the node embedded at `head`.
fn fill_list(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

struct Fixture<'a> {
    plugin: &'a Plugin,
    types: HashMap<[u8; 4], u32>,
    forms: HashMap<u32, u32>,
    gaps: &'a RefCell<BTreeMap<String, usize>>,
}

/// The player constructor initializes a Havok controller, removes the actor from
/// water and sets camera FOV. Give it a scene graph and a minimal TES with
/// that root and the game's water system. No cells or NIFs are loaded.
fn start_player_scene(e: &mut Engine) {
    // As in havok_bodies, skip NIF loader registration without a stream map.
    if e.mem.u32(0x011f_4784) == 0 {
        e.register(0x00a6_4900, |_, _| engine::Ret::default());
    }
    e.call(0x00c6_8230, &[]);
    // InitTES allocates 0xc4 bytes. Only the root and water fields are populated here.
    let tes = e.mem.alloc(0xc4);
    let node = e.call(0x00aa_13e0, &[0xc0]).u32();
    let root = e.call(0x0087_8610, &[node, 0x0108_2c9c, 0, 0]).u32();
    e.call(0x0066_b0d0, &[0x011d_eb7c, root]);
    e.call(0x0066_b0d0, &[tes + 0xc, root]);
    e.mem.set_u32(0x011d_ea10, tes);
    e.call(0x0045_0c50, &[tes]);
}

impl Fixture<'_> {
    /// The generated form for a referenced form id (0 when its record is
    /// not in the plugin or the exe has no type for its signature).
    fn form(&mut self, e: &mut Engine, id: u32) -> u32 {
        if let Some(form) = self.forms.get(&id) {
            return *form;
        }
        // During loading, constructors must not record changes in the save game.
        // 004623f0 returns the previous recording state and ignores its receiver.
        let recording = e.call(0x0046_23f0, &[0, 0]).u32();
        let form = if id == 0x14 {
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                start_player_scene(e);
                let block = e.call(0x0040_1000, &[0xe50]).u32();
                let player = e.call(0x0093_8180, &[block]).u32();
                assert_ne!(player, 0, "player constructor returned null");
                player
            }));
            match made {
                Ok(player) => {
                    e.mem.set_u32(PLAYER, player);
                    player
                }
                Err(payload) => {
                    let text = panic_text(payload.as_ref());
                    let key = format!("player: {}", text.lines().next().unwrap_or(""));
                    *self.gaps.borrow_mut().entry(key).or_default() += 1;
                    0
                }
            }
        } else {
            let signature = match self.plugin.get(FormId(id)) {
                Some(entry) => entry.header.kind.0,
                None => *b"----",
            };
            match self.types.get(&signature).copied() {
                Some(kind) => {
                    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        // TESDataHandler loads placed references and dialogue topics
                        // through separate constructors outside CreateFormOfType.
                        match &signature {
                            b"REFR" | b"ACHR" | b"ACRE" => e.call(0x0056_4480, &[kind, 1]).u32(),
                            b"DIAL" => {
                                let block = e.call(0x0040_1000, &[0x48]).u32();
                                if block == 0 {
                                    0
                                } else {
                                    e.call(0x0061_8580, &[block, 0]).u32()
                                }
                            }
                            _ => e.call(CREATE_FORM_OF_TYPE, &[kind]).u32(),
                        }
                    }));
                    match made {
                        Ok(0) => {
                            let key = format!(
                                "{}: factory returned null",
                                String::from_utf8_lossy(&signature)
                            );
                            *self.gaps.borrow_mut().entry(key).or_default() += 1;
                            0
                        }
                        Ok(form) => form,
                        Err(payload) => {
                            let text = panic_text(payload.as_ref());
                            let key = format!(
                                "{}: {}",
                                String::from_utf8_lossy(&signature),
                                text.lines().next().unwrap_or("")
                            );
                            *self.gaps.borrow_mut().entry(key).or_default() += 1;
                            0
                        }
                    }
                }
                None => {
                    let key = format!("{}: not generated", String::from_utf8_lossy(&signature));
                    *self.gaps.borrow_mut().entry(key).or_default() += 1;
                    0
                }
            }
        };
        e.call(0x0046_23f0, &[0, recording]);
        if form != 0 {
            // SetFormID also registers the form for lookup by script commands.
            e.call(0x0048_5c10, &[form, id, 0]);
            assert_eq!(e.call(0x0048_39c0, &[id]).u32(), form, "form lookup");
        }
        self.forms.insert(id, form);
        if form != 0 && id != 0x14 {
            if e.mem.u8(form + 4) == 0x47 {
                load_quest_fields(e, self, id, form);
            } else {
                self.attach_base(e, id, form);
            }
        }
        form
    }

    // GetLocked checks the base type even when there is no lock.
    fn attach_base(&mut self, e: &mut Engine, id: u32, form: u32) {
        let Some(entry) = self.plugin.get(FormId(id)) else {
            return;
        };
        if !matches!(&entry.header.kind.0, b"REFR" | b"ACHR" | b"ACRE") {
            return;
        }
        let reference = self.plugin.record(entry).expect("placed reference");
        let Some(name) = subrecord(&reference, b"NAME") else {
            return;
        };
        let base_id = u32::from_le_bytes(name.try_into().expect("NAME form ID"));
        let base = self.form(e, base_id);
        if base != 0 {
            e.call(0x0057_5690, &[form, base]);
            let entry = self.plugin.get(FormId(base_id)).expect("base form");
            let record = self.plugin.record(entry).expect("base record");
            if let Some((script, locals)) = linked_script(e, self, &record) {
                // TESObjectREFR::GetScriptVariables reads the reference's ExtraScript.
                let list = form + 0x44;
                e.call(0x0041_9ed0, &[list, script]);
                e.call(0x0041_9f80, &[list, locals]);
                assert_eq!(e.call(0x0056_73e0, &[form]).u32(), locals);
            }
        }
    }
}

fn subrecord<'r>(record: &'r Record, kind: &[u8; 4]) -> Option<&'r [u8]> {
    record.get(FourCC(*kind)).map(|s| s.data.as_slice())
}

/// Populate Script::listVariables from the plugin before creating locals.
fn load_variables(e: &mut Engine, script: u32, record: &Record) {
    let mut variables = Vec::new();
    let mut pending_local: Option<u32> = None;
    for sub in &record.subrecords {
        match &sub.kind.0 {
            b"SLSD" => {
                // ScriptVariable: SCRIPT_LOCAL (0x18) then the name string.
                let variable = e.mem.alloc(0x20);
                e.mem.write(variable, &sub.data[..sub.data.len().min(0x18)]);
                variables.push(variable);
                pending_local = Some(variable);
            }
            b"SCVR" => {
                if let Some(variable) = pending_local.take() {
                    let text = e.mem.alloc(sub.data.len() as u32 + 1);
                    e.mem.write(text, &sub.data);
                    let length = sub
                        .data
                        .iter()
                        .position(|b| *b == 0)
                        .unwrap_or(sub.data.len());
                    e.mem.set_u32(variable + 0x18, text);
                    e.mem.set_u16(variable + 0x1c, length as u16);
                    e.mem.set_u16(variable + 0x1e, length as u16 + 1);
                }
            }
            _ => {}
        }
    }
    fill_list(e, script + 0x4c, &variables);
}

/// A condition can read another quest's locals (0059e300) even though
/// the probe only executes the current script. Build objective indices and
/// locals once per referenced quest without following further references.
fn load_quest_fields(e: &mut Engine, fixture: &mut Fixture<'_>, id: u32, quest: u32) {
    let plugin = fixture.plugin;
    let Some(entry) = plugin.get(FormId(id)) else {
        return;
    };
    let record = plugin.record(entry).expect("QUST");
    // SetObjectiveDisplayed looks up QOBJ by index on the owning quest.
    let mut objectives = Vec::new();
    for sub in &record.subrecords {
        if &sub.kind.0 == b"QOBJ" {
            let index = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
            let block = e.call(0x0040_1000, &[0x24]).u32();
            let objective = e.call(0x005e_c090, &[block]).u32();
            e.mem.set_u32(objective + 4, index);
            e.mem.set_u32(objective + 0x10, quest);
            objectives.push(objective);
        }
    }
    fill_list(e, quest + 0x4c, &objectives);
    if let Some((script, locals)) = linked_script(e, fixture, &record) {
        e.mem.set_u32(quest + 0x1c, script);
        e.mem.set_u32(quest + 0x5c, locals);
    }
}

/// References can share a script but each needs its own variable values.
fn linked_script(e: &mut Engine, fixture: &mut Fixture<'_>, owner: &Record) -> Option<(u32, u32)> {
    let link = subrecord(owner, b"SCRI")?;
    let script_id = u32::from_le_bytes(link.try_into().expect("SCRI form ID"));
    let plugin = fixture.plugin;
    let entry = plugin.get(FormId(script_id))?;
    if entry.header.kind.0 != *b"SCPT" {
        return None;
    }
    let record = plugin.record(entry).expect("SCPT");
    let script = fixture.form(e, script_id);
    if script == 0 {
        return None;
    }
    if e.mem.u32(script + 0x4c) == 0 {
        load_variables(e, script, &record);
    }
    let locals = e.call(0x005a_bf60, &[script]).u32();
    Some((script, locals))
}

/// Builds the script, its locals and the referenced forms, then runs the
/// script once.
fn run_one(
    exe: &Path,
    plugin: &Plugin,
    record: &Record,
    gaps: &RefCell<BTreeMap<String, usize>>,
    lines: &Rc<Cell<u32>>,
    last_command: &Rc<Cell<i32>>,
    logged: &Rc<RefCell<Vec<u32>>>,
) -> Outcome {
    let mut e = Engine::with_exe(exe).expect("checked installation");
    exe_startup::start(&mut e, start_allocator);
    // Construct the audio singleton queried by script commands. This probe
    // leaves playback disabled and starts no audio thread.
    e.call(0x00ae_a020, &[]);
    // PlayMovie pauses the I/O manager before calling the movie player.
    let block = e.call(0x0040_1000, &[0xa0]).u32();
    let io = e.call(0x00c3_da50, &[block]).u32();
    e.mem.set_u32(0x0120_2d98, io);
    let block = e.call(0x0040_1000, &[0x54]).u32();
    let movie = e.call(0x0086_70e0, &[block]).u32();
    e.mem.set_u32(0x0126_fac4, movie);
    // FaceGen interns texture names while constructing NPCs.
    e.call(0x00a5_b630, &[]);
    // TES creates the data handler before loading forms.
    let block = e.call(0x0040_1000, &[0x63c]).u32();
    let handler = e.call(0x0045_d270, &[block]).u32();
    e.mem.set_u32(0x011c_3f2c, handler);
    // BGSSaveLoadGame::Create supplies the change map used by script commands.
    e.call(0x0084_7480, &[]);
    // Script commands queue autosaves on a separate manager. Construct it as
    // in 0084fc70, without running the frame update that processes requests.
    let block = e.call(0x0040_1000, &[0x38]).u32();
    let manager = e.call(0x0084_fda0, &[block]).u32();
    e.mem.set_u32(0x011d_e134, manager);
    // bLoadingFiles keeps TESForm from assigning dynamic IDs to records with plugin IDs.
    e.mem.set_u8(handler + 0x620, 1);
    // ActorValue::RegisterActorValues installs the metadata used by stat queries.
    e.call(0x0066_f260, &[]);
    let types = form_types(&e);
    let mut fixture = Fixture {
        plugin,
        types,
        forms: HashMap::new(),
        gaps,
    };
    let (Some(header), Some(code)) = (subrecord(record, b"SCHR"), subrecord(record, b"SCDA"))
    else {
        return Outcome::Other("record without SCHR/SCDA".into());
    };
    // Commands can query the global player without an explicit SCRO reference.
    let player = fixture.form(&mut e, 0x14);
    let base = fixture.form(&mut e, 7);
    let script = e.call(CREATE_FORM_OF_TYPE, &[0x11]).u32();
    e.call(0x0048_5c10, &[script, record.header.form_id.0, 0]);
    fixture.forms.insert(record.header.form_id.0, script);
    // Script (Xbox PDB): m_header +0x18, m_data +0x30, pOwnerQuest +0x40,
    // listRefObjects +0x44, listVariables +0x4c.
    e.mem
        .write(script + 0x18, &header[..header.len().min(0x14)]);
    let data = e.mem.alloc(code.len() as u32);
    e.mem.write(data, code);
    e.mem.set_u32(script + 0x30, data);
    load_variables(&mut e, script, record);
    let mut objects = Vec::new();
    for sub in &record.subrecords {
        if matches!(&sub.kind.0, b"SCRO" | b"SCRV") {
            let word = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
            // SCRIPT_REFERENCED_OBJECT (Xbox PDB): form +8, variable +0xc.
            let object = e.mem.alloc(0x10);
            if &sub.kind.0 == b"SCRO" {
                let form = fixture.form(&mut e, word);
                e.mem.set_u32(object + 8, form);
            } else {
                e.mem.set_u32(object + 0xc, word);
            }
            objects.push(object);
        }
    }
    fill_list(&mut e, script + 0x44, &objects);
    e.mem.set_u8(handler + 0x620, 0);
    // InitTES attaches the base NPC (form 7) after form loading. The probe
    // uses the constructor defaults, without the player's saved stats.
    if player != 0 && base != 0 {
        e.call(0x0057_5690, &[player, base]);
    }
    // The quest's locals, as the quest keeps them (TESQuest +0x5c).
    let locals = e.call(0x005a_bf60, &[script]).u32();

    // Script::Run returns the references-changed flag, not a success flag.
    // Count BEGIN here too so an inactive block differs from no evaluation.
    let evaluated = Rc::new(Cell::new(None));
    let last_result = evaluated.clone();
    let (lines, last_command, logged) = (lines.clone(), last_command.clone(), logged.clone());
    e.register_double(EVALUATE_LINE, move |e, a| {
        if a[2] != 0x10 {
            lines.set(lines.get() + 1);
        }
        last_command.set(a[2] as i32);
        let ok = engine::units::fallout_shared::tesscriptrunmanager::runner_evaluate_line(
            e,
            engine::Ptr::new(a[0]),
            engine::Ptr::new(a[1]),
            a[2] as i32,
            engine::Ptr::new(a[3]),
            engine::Ptr::new(a[4]),
            a[5],
            engine::Ptr::new(a[6]),
            a[7],
            a[8] as u8 != 0,
            a[9] as u8 != 0,
        );
        last_result.set(Some(ok));
        engine::Ret {
            eax: u32::from(ok),
            ..engine::Ret::default()
        }
    });
    e.register_double(LOG, move |_, a| {
        logged.borrow_mut().push(a.first().copied().unwrap_or(0));
        engine::Ret::default()
    });
    // What 0060d4d0 does with the quest's script and locals.
    // SCRIPT_HEADER::dataSize (Xbox PDB), cleared by a failed parse.
    let size = e.mem.u32(script + 0x20);
    let trace_lines: Option<usize> = std::env::var("NV_SCRIPT_TRACE")
        .ok()
        .map(|v| v.parse().unwrap_or(40));
    let trace = trace_lines.is_some();
    if trace {
        e.call_log = Some(Vec::new());
    }
    // Print the last calls even when the interpreter stops, then let the outer probe classify it.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        e.call(SCRIPT_RUN, &[script, 0, locals, 0, 0])
    }));
    if trace {
        for (address, words) in e
            .call_log
            .take()
            .unwrap_or_default()
            .iter()
            .rev()
            .take(trace_lines.unwrap_or(40))
            .rev()
        {
            eprintln!("  {address:08x} {words:08x?}");
        }
    }
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
    if e.mem.u32(script + 0x20) != size {
        return Outcome::Logged(0);
    }
    match evaluated.get() {
        None => Outcome::NoLines,
        Some(true) => Outcome::Completed,
        Some(false) => Outcome::Other("EvaluateLine returned false".into()),
    }
}

#[test]
#[ignore = "needs the player's FalloutNV.exe and FalloutNV.esm (set NV_DATA)"]
fn quest_scripts_run_through_the_game_interpreter() {
    let data = PathBuf::from(std::env::var("NV_DATA").expect("NV_DATA: the game's Data folder"));
    let exe = engine::exe::installed_exe(&data);
    engine::exe::verify(&exe).unwrap_or_else(|e| panic!("{e}"));
    let plugin = Plugin::open(data.join("FalloutNV.esm")).expect("FalloutNV.esm");

    // Referenced forms whose generation stopped, by signature and stop.
    let gaps = RefCell::new(BTreeMap::new());

    std::panic::set_hook(Box::new(|_| {}));
    let mut runs = Vec::new();
    for entry in plugin.records_of_type(FourCC(*b"SCPT")) {
        let record = plugin.record(entry).expect("SCPT");
        // SCRIPT_HEADER::bIsQuestScript (Xbox PDB), SCHR +0x10.
        let Some(header) = subrecord(&record, b"SCHR") else {
            continue;
        };
        if header.get(0x10) != Some(&1) {
            continue;
        }
        let name = record.editor_id().unwrap_or_default();
        if let Ok(only) = std::env::var("NV_SCRIPT") {
            if name != only {
                continue;
            }
        }
        let id = record.header.form_id.0;
        let lines = Rc::new(Cell::new(0));
        let last_command = Rc::new(Cell::new(0));
        let logged = Rc::new(RefCell::new(Vec::new()));
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_one(
                &exe,
                &plugin,
                &record,
                &gaps,
                &lines,
                &last_command,
                &logged,
            )
        }));
        let outcome = match result {
            Ok(outcome) => logged
                .borrow()
                .first()
                .copied()
                .map_or(outcome, Outcome::Logged),
            Err(payload) => classify(&panic_text(payload.as_ref())),
        };

        runs.push(Run {
            name: format!("{name} ({id:08X})"),
            outcome,
            lines: lines.get(),
            last_command: last_command.get(),
        });
    }
    let _ = std::panic::take_hook();

    let completed = runs
        .iter()
        .filter(|r| matches!(r.outcome, Outcome::Completed))
        .count();
    let mut no_lines = 0;
    let mut open: BTreeMap<u32, Vec<&Run>> = BTreeMap::new();
    let mut logged: BTreeMap<u32, Vec<&Run>> = BTreeMap::new();
    let mut other: BTreeMap<String, Vec<&Run>> = BTreeMap::new();
    for run in &runs {
        match &run.outcome {
            Outcome::NoLines => no_lines += 1,
            Outcome::Completed => {}
            Outcome::Open(address) => open.entry(*address).or_default().push(run),
            Outcome::Logged(format) => logged.entry(*format).or_default().push(run),
            Outcome::Other(text) => other.entry(text.clone()).or_default().push(run),
        }
    }
    let executed = runs
        .iter()
        .filter(|r| matches!(r.outcome, Outcome::Completed) && r.lines > 0)
        .count();
    println!(
        "quest scripts: {}, no lines evaluated: {no_lines}, clean runs: {completed} ({executed} reached block lines), block lines evaluated: {}",
        runs.len(),
        runs.iter().map(|r| r.lines).sum::<u32>()
    );
    let mut by_count: Vec<_> = open.iter().collect();
    by_count.sort_by_key(|(_, list)| std::cmp::Reverse(list.len()));
    println!(
        "stopped in an untranslated function ({} addresses):",
        open.len()
    );
    for (address, list) in by_count {
        let mut commands: Vec<String> = list
            .iter()
            .map(|r| format!("{:04x}", r.last_command))
            .collect();
        commands.sort();
        commands.dedup();
        println!(
            "  {address:08x}: {} scripts (line opcodes {}), e.g. {}",
            list.len(),
            commands.join(" "),
            list[0].name
        );
    }
    println!("first diagnostic (log format address; 00000000: data size cleared, nothing logged):");
    for (format, list) in &logged {
        println!(
            "  {format:08x}: {} scripts, e.g. {}",
            list.len(),
            list[0].name
        );
    }
    println!("other stops:");
    for (text, list) in &other {
        println!("  {text}: {} scripts, e.g. {}", list.len(), list[0].name);
    }
    println!("referenced forms not generated (signature: stop, references):");
    for (key, count) in gaps.borrow().iter() {
        println!("  {key}: {count}");
    }
    assert!(!runs.is_empty(), "no quest scripts found");
    // A selected script may have no active block. A full run should reach the interpreter.
    if std::env::var("NV_SCRIPT").is_err() {
        assert!(
            runs.iter().any(|r| r.lines > 0),
            "no quest block lines evaluated"
        );
    }
}
