//! What a DLL gets for a Windows call that MCI does not provide: the failure that the function's
//! documentation names, and a line in the log. The engine stops at such a call, which is right for
//! the game: its calls are known. A plugin may ask for anything.
//!
//! - [`check`]: functions that the engine answers for some arguments only. They are looked at
//!   before the engine's function runs. Nothing is caught afterwards, so no lock is left held and
//!   nothing half done. Off in tests and with `NV_SE_STRICT=1`: the engine then stops as for the
//!   game.
//! - [`NOBODY`]: functions that nobody answers.
//! - [`direct_input`]: the engine's DirectInput refuses a few things by itself; here they are
//!   only logged.
//!
//! Each row is from the function's own documentation. What has no failure to answer with is not
//! here and stops the game as before; the README names the calls that have one and still stop.
//! A function without an answer and without a row gets 0, which some functions mean as success;
//! the log says "not in the table".
//!
//! The log's line, once for a function, argument and DLL, and again at the 10th, 100th, ... call:
//! `script extender: unsupported call | DLL | FUNCTION | ARGUMENT | answer 0x0 error 120 | count 1`
//! At a normal end those that came more than once follow with `total` in place of `count`.

use super::win::{error, opens_settings, wide};
use super::x86::{module_at, place, text, DIRECT_INPUT_PLACE, TEXT};
use engine_core::prelude::*;
use engine_core::real_threads::kernel_guard;
use engine_core::units::platform::KernelObject;
use engine_platform::d3d9;
use engine_platform::dinput;
use engine_platform::files;
use engine_platform::host_paths;
use std::collections::BTreeMap;
use std::string::String;
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Mutex, PoisonError};

/// `ERROR_CALL_NOT_IMPLEMENTED`, the last error of a call that is not provided.
const NOT_IMPLEMENTED: u32 = 120;
/// `ERROR_NOACCESS`: what `FindClose` leaves for a handle that is no search (measured, files.rs).
const NO_ACCESS: u32 = 998;
/// `ERROR_NO_MORE_FILES`: what the process list leaves at its end or without one.
const NO_MORE_FILES: u32 = 18;
/// `ERROR_NO_MORE_ITEMS`: the end of a list that is asked for by number.
const NO_MORE_ITEMS: u32 = 259;
const FILE_NOT_FOUND: u32 = 2;
const INVALID_HANDLE: u32 = 6;
const BAD_NETPATH: u32 = 53;
/// `WSASYSNOTREADY`: there is no network.
const NO_NETWORK: u32 = 10091;
const E_NOTIMPL: u32 = 0x8000_4001;
const E_FAIL: u32 = 0x8000_4005;
const D3DERR_NOTAVAILABLE: u32 = 0x8876_086a;
const D3DERR_INVALIDCALL: u32 = 0x8876_086c;
const DXGI_ERROR_UNSUPPORTED: u32 = 0x887a_0004;
/// `INVALID_HANDLE_VALUE`, `INVALID_FILE_SIZE`, `WAIT_FAILED`, `TIME_ZONE_ID_INVALID`, and -1.
const MINUS_ONE: u32 = u32::MAX;
/// GDI+'s status `NotImplemented`.
const GDIP_NOT_IMPLEMENTED: u32 = 6;
/// `SE_ERR_ACCESSDENIED`.
const NOT_STARTED: u32 = 5;
const MMIOERR_CANNOTWRITE: u32 = 0x106;
const MMIOERR_CANNOTSEEK: u32 = 0x107;
const MMIOERR_CHUNKNOTFOUND: u32 = 0x109;
const MMIOERR_UNBUFFERED: u32 = 0x10a;
const MMIOERR_INVALIDFILE: u32 = 0x110;
const MMSYSERR_INVALPARAM: u32 = 11;

static ANSWERS: AtomicBool = AtomicBool::new(false);
/// Whether a DLL gets a failure where the engine would stop.
pub fn answer(on: bool) {
    ANSWERS.store(on, Relaxed);
}
/// For a game, unless `NV_SE_STRICT=1`.
pub fn start() {
    answer(std::env::var("NV_SE_STRICT").map_or(true, |v| v != "1"));
    engine_platform::on_end(totals);
}

/// A call that is refused: its argument for the log, the answer, and the last error if the
/// function sets one.
pub struct Refusal {
    what: String,
    eax: u32,
    error: Option<u32>,
}
fn refusal(what: impl Into<String>, eax: u32) -> Option<Refusal> {
    Some(Refusal {
        what: what.into(),
        eax,
        error: Some(NOT_IMPLEMENTED),
    })
}
/// The same for a function that answers with its error and sets no last error.
fn status(what: impl Into<String>, eax: u32) -> Option<Refusal> {
    Some(Refusal {
        what: what.into(),
        eax,
        error: None,
    })
}

/// Looks at a call's words, `i` from 0, without changing anything of the engine's.
pub type Check = fn(&mut Engine, &Words) -> Option<Refusal>;
pub struct Words(u32);
impl Words {
    fn at(&self, e: &Engine, i: u32) -> u32 {
        e.mem.u32(self.0 + 4 + 4 * i)
    }
}

/// The check of the function `name`, if the engine stops at some of its arguments.
pub fn check(name: &str) -> Option<Check> {
    Some(match name {
        // --- files ---
        "FindFirstFileA" | "FindFirstFileExA" => |e, w| {
            let name = e.mem.cstr(w.at(e, 0));
            search(e, name)
        },
        "FindFirstFileW" | "FindFirstFileExW" => |e, w| {
            let name = narrow(e, w.at(e, 0));
            search(e, name)
        },
        "FindNextFileA" | "FindNextFileW" => |e, w| {
            let ours = is(e, w.at(e, 0), |o| matches!(o, KernelObject::FindFile(_)));
            (!ours).then(|| Refusal {
                what: "a handle that is no search".into(),
                eax: 0,
                error: Some(INVALID_HANDLE),
            })
        },
        "FindClose" => |e, w| {
            let h = w.at(e, 0);
            let ours = h == MINUS_ONE || is(e, h, |o| matches!(o, KernelObject::FindFile(_)));
            (!ours).then(|| Refusal {
                what: "a handle that is no search".into(),
                eax: 0,
                error: Some(NO_ACCESS),
            })
        },
        "MoveFileExA" => |e, w| {
            let elsewhere = not_here(e, w, &[0, 1], false, 0);
            let name = e.mem.cstr(w.at(e, 0));
            elsewhere.or_else(|| move_folder(e, name))
        },
        "MoveFileExW" => |e, w| {
            let elsewhere = not_here(e, w, &[0, 1], true, 0);
            let name = narrow(e, w.at(e, 0));
            elsewhere.or_else(|| move_folder(e, name))
        },
        "CreateFileA" | "GetFileAttributesA" => |e, w| not_here(e, w, &[0], false, MINUS_ONE),
        "CreateFileW" | "CreateFile2" | "GetFileAttributesW" => {
            |e, w| not_here(e, w, &[0], true, MINUS_ONE)
        }
        "GetFileAttributesExA"
        | "CreateDirectoryA"
        | "DeleteFileA"
        | "PathIsDirectoryA"
        | "PathFileExistsA" => |e, w| not_here(e, w, &[0], false, 0),
        "GetFileAttributesExW" | "CreateDirectoryW" | "DeleteFileW" => {
            |e, w| not_here(e, w, &[0], true, 0)
        }
        "CopyFileA" | "MoveFileA" => |e, w| not_here(e, w, &[0, 1], false, 0),
        "GetFullPathNameA" => |e, w| {
            let name = e.mem.cstr(w.at(e, 0));
            not_full(&name)
        },
        "GetFullPathNameW" => |e, w| {
            let name = narrow(e, w.at(e, 0));
            not_full(&name)
        },
        "ReadFile" | "WriteFile" => |e, w| {
            if w.at(e, 4) == 0 {
                return None;
            }
            let done = w.at(e, 3);
            if done != 0 {
                e.mem.set_u32(done, 0);
            }
            refusal("overlapped", 0)
        },
        "GetFileSizeEx" => |e, w| no_file(e, w, 0),
        "GetFileSize" => |e, w| no_file(e, w, MINUS_ONE),
        "GetFileInformationByHandleEx" => |e, w| match w.at(e, 1) {
            1 => no_file(e, w, 0),
            _ => None,
        },
        "CreateFileMappingA" | "CreateFileMappingW" => |e, w| no_file(e, w, 0),
        // The list of the sections or of a section's keys: none, an empty list.
        "GetPrivateProfileStringA" => |e, w| {
            let what = match (w.at(e, 0), w.at(e, 1)) {
                (0, _) => "no section",
                (_, 0) => "no key",
                _ => return None,
            };
            let (to, room) = (w.at(e, 3), w.at(e, 4));
            for i in 0..if to == 0 { 0 } else { room.min(2) } {
                e.mem.set_u8(to + i, 0);
            }
            refusal(what, 0)
        },
        // `CSIDL_FLAG_CREATE`, or a folder the machine table does not have. The path is empty on a
        // failure.
        "SHGetFolderPathA" => |e, w| {
            let (folder, to) = (w.at(e, 1), w.at(e, 4));
            let known = folder & 0x8000 == 0 && {
                let _guard = kernel_guard(e);
                d3d9::folder_path(e, folder).is_some()
            };
            if known {
                return None;
            }
            if to != 0 {
                e.mem.set_u8(to, 0);
            }
            status(format!("folder {folder:#x}"), E_NOTIMPL)
        },
        // --- threads ---
        "CreateEventA" | "CreateSemaphoreA" => |e, w| {
            let name = w.at(e, 3);
            if name == 0 {
                return None;
            }
            refusal(format!("the name {}", text(e, name)), 0)
        },
        "WaitForSingleObject" | "WaitForSingleObjectEx" => |e, w| {
            let h = w.at(e, 0);
            let odd =
                |o: &KernelObject| matches!(o, KernelObject::FindFile(_) | KernelObject::Heap);
            if !is(e, h, odd) {
                return None;
            }
            refusal("a search or a heap", MINUS_ONE)
        },
        // --- windows ---
        // -4 is the bridge's own answer, -16 and -20 the engine's.
        "GetWindowLongA" => |e, w| match w.at(e, 1) as i32 {
            -4 | -16 | -20 => None,
            index => refusal(format!("index {index}"), 0),
        },
        // 0 without a last error, by its documentation.
        "GetSystemMetrics" => |e, w| {
            let index = w.at(e, 0);
            let known = {
                let _guard = kernel_guard(e);
                d3d9::system_metric(e, index).is_some()
            };
            if known {
                return None;
            }
            status(format!("index {index}"), 0)
        },
        "ShellExecuteA" => |e, w| {
            let (verb, file) = (w.at(e, 1), w.at(e, 2));
            if file != 0 && (opens_settings(e, verb, file) || engine_opens(e, verb, file)) {
                return None;
            }
            refusal(text(e, file), NOT_STARTED)
        },
        // --- sound files: as the engine's mmio.rs provides them ---
        "mmioOpenA" => |e, w| {
            let (info, flags) = (w.at(e, 1), w.at(e, 2));
            let field = |e: &Engine, o: u32| e.mem.u32(info + o);
            if info != 0
                && flags == 0x1_0000
                && field(e, 8) != 0
                && field(e, 0x14) == 0
                && field(e, 0x18) == 0
            {
                return None;
            }
            if info != 0 {
                e.mem.set_u32(info + 0xc, MMIOERR_INVALIDFILE);
            }
            status(format!("flags {flags:#x}"), 0)
        },
        "mmioClose" => |e, w| only_flags(w.at(e, 1), &[0], MMIOERR_CANNOTWRITE),
        "mmioRead" => |e, w| {
            let count = w.at(e, 2);
            if count < 8192 {
                return None;
            }
            status(format!("{} bytes", count as i32), MINUS_ONE)
        },
        "mmioDescend" => |e, w| only_flags(w.at(e, 3), &[0, 0x10], MMIOERR_CHUNKNOTFOUND),
        "mmioAscend" => |e, w| {
            let (h, chunk, flags) = (w.at(e, 0), w.at(e, 1), w.at(e, 2));
            if flags != 0 || e.mem.u32(chunk + 0x10) & 0x1_0000 != 0 {
                return status("after writing", MMIOERR_CANNOTSEEK);
            }
            let next = e.mem.u32(h + 0x1c).wrapping_sub(e.mem.u32(h + 0x18));
            let now = e.mem.u32(h + 0x28).wrapping_add(next);
            let size = e.mem.u32(chunk + 4).wrapping_add(1) & !1;
            if e.mem.u32(chunk + 0xc).wrapping_add(size) >= now {
                return None;
            }
            status("backwards", MMIOERR_CANNOTSEEK)
        },
        "mmioGetInfo" => |e, w| only_flags(w.at(e, 2), &[0], MMSYSERR_INVALPARAM),
        "mmioAdvance" => |e, w| only_flags(w.at(e, 2), &[0], MMIOERR_UNBUFFERED),
        _ => return None,
    })
}
fn only_flags(flags: u32, known: &[u32], answer: u32) -> Option<Refusal> {
    if known.contains(&flags) {
        return None;
    }
    status(format!("flags {flags:#x}"), answer)
}
/// Whether the handle is open and its object is one of these.
fn is(e: &Engine, handle: u32, these: impl Fn(&KernelObject) -> bool) -> bool {
    let _guard = kernel_guard(e);
    e.kernel.objects.get(&handle).is_some_and(these)
}
/// Word 0 is an open handle, but not a file's.
fn no_file(e: &mut Engine, w: &Words, answer: u32) -> Option<Refusal> {
    if !is(e, w.at(e, 0), |o| !matches!(o, KernelObject::File(_))) {
        return None;
    }
    refusal("a handle that is no file", answer)
}
/// A `W` call's path as the bridge gives it to the engine.
fn narrow(e: &Engine, at: u32) -> Vec<u8> {
    if at == 0 {
        return vec![];
    }
    let byte = |c: char| u8::try_from(c as u32).unwrap_or(b'?');
    wide(e, at).chars().map(byte).collect()
}
/// The failure `answer` if one of the paths at the words `at` is a device's or on another machine:
/// Windows gives it where there is no such device or machine.
fn not_here(e: &Engine, w: &Words, at: &[u32], is_wide: bool, answer: u32) -> Option<Refusal> {
    at.iter().find_map(|&i| match w.at(e, i) {
        0 => None,
        p if is_wide => elsewhere(&narrow(e, p), answer),
        p => elsewhere(&e.mem.cstr(p), answer),
    })
}
fn elsewhere(name: &[u8], answer: u32) -> Option<Refusal> {
    let path = String::from_utf8_lossy(name).replace('/', "\\");
    // One leading `/` or two are this system's own root.
    if !name.starts_with(b"\\") || host_paths::unix_text(&path) != Err(host_paths::NotHere::Unc) {
        return None;
    }
    let device = path.starts_with(r"\\.\")
        || path.starts_with(r"\\?\") && !path.to_ascii_uppercase().starts_with(r"\\?\UNC\");
    Some(Refusal {
        eax: answer,
        error: Some(if device { FILE_NOT_FOUND } else { BAD_NETPATH }),
        what: path,
    })
}
/// `GetFullPathName` of a device's path or one on another machine: it is full as it is, unless
/// Windows would take something out of it.
fn not_full(name: &[u8]) -> Option<Refusal> {
    let path = String::from_utf8_lossy(name).replace('/', "\\");
    let mut names = path.strip_prefix(r"\\")?.split('\\').skip(1).peekable();
    while let Some(name) = names.next() {
        if name.ends_with(['.', ' ']) || name.is_empty() && names.peek().is_some() {
            return refusal(path, 0);
        }
    }
    None
}
/// How long the file's name at the end of such a path is, in characters of a `W` call. None: the
/// path ends in a separator, or is a machine's folder or a device's root itself.
pub fn name_elsewhere(path: &str) -> Option<usize> {
    let names: Vec<&str> = path.trim_start_matches('\\').split('\\').collect();
    let root = match names[0] {
        "." | "?" if names.get(1).is_some_and(|n| n.eq_ignore_ascii_case("UNC")) => 4,
        "." | "?" => 1,
        _ => 2,
    };
    let name = names[names.len() - 1];
    (names.len() > root && !name.is_empty()).then(|| name.encode_utf16().count())
}
/// A folder that a plugin or the game made in this run: the engine has it, the disk has not.
fn made_folder(e: &Engine, path: &[u8]) -> bool {
    files::attributes(e, path).is_some_and(|a| a & 0x10 != 0) && !files::host_path(path).is_dir()
}
/// `FindFirstFile`: wildcards in a folder's name, a folder made in this run by its own name or with
/// a pattern that finds its `.`, and a separator at the end.
fn search(e: &mut Engine, name: Vec<u8>) -> Option<Refusal> {
    if let Some(refused) = elsewhere(&name, MINUS_ONE) {
        return Some(refused);
    }
    let _guard = kernel_guard(e);
    let path = files::full_path(e, &name);
    let wild = |b: &u8| matches!(b, b'*' | b'?');
    let cut = path.iter().rposition(|b| matches!(b, b'\\' | b'/'));
    let refused = if name.iter().any(wild) {
        let (folder, pattern) = path.split_at(cut.unwrap_or(0));
        let finds_all = pattern.iter().skip(1).all(|b| b"*?.".contains(b));
        cut.is_none() || folder.iter().any(wild) || (finds_all && made_folder(e, folder))
    } else {
        let ends = cut.is_some_and(|cut| cut + 1 == path.len());
        made_folder(e, &path) || (ends && !files::host_path(&path).is_dir())
    };
    if !refused {
        return None;
    }
    refusal(String::from_utf8_lossy(&path), MINUS_ONE)
}
fn move_folder(e: &mut Engine, name: Vec<u8>) -> Option<Refusal> {
    let _guard = kernel_guard(e);
    let path = files::full_path(e, &name);
    if files::attributes(e, &path).is_none_or(|a| a & 0x10 == 0) {
        return None;
    }
    refusal(format!("the folder {}", String::from_utf8_lossy(&path)), 0)
}
/// The two files that the engine's `ShellExecuteA` has an answer for.
fn engine_opens(e: &Engine, verb: u32, file: u32) -> bool {
    let name = e.mem.cstr(file).to_ascii_lowercase();
    let _guard = kernel_guard(e);
    name.ends_with(b"falloutnvlauncher.exe")
        || (verb != 0
            && e.mem.cstr(verb) == b"open"
            && name.ends_with(b".fos.txt")
            && files::made_in_this_run(e, &name))
}

/// What a function that nobody answers gives.
#[derive(Clone, Copy)]
enum Fails {
    /// FALSE, NULL or a count of 0, with the last error.
    Zero,
    /// The same with a last error of its own.
    Error(u32),
    /// This value, with the last error.
    With(u32),
    /// This value, without one: a status, or a function that sets none.
    Status(u32),
    /// The same, and 0 where the pointer at this word (from 0) leads: no path, nothing to free.
    Cleared(u32, u32),
    /// It returns nothing, or has no failure: 0, as before there was this table.
    Nothing,
}
/// The functions without an answer that the DLLs of the measured list and Wine's C runtime import,
/// and a few more. 0 would mean success for those with `Status` other than 0, `Cleared` or `With`.
const NOBODY: [(Fails, &str); 17] = [
    (
        Fails::Zero,
        "OpenProcessToken EnumerateLoadedModules SymCleanup SymFromAddr SymFunctionTableAccess
        SymGetLineFromAddr SymGetModuleBase SymGetModuleInfo SymInitialize UnDecorateSymbolName
        CopyFileW DeviceIoControl GetFileTime GetPhysicallyInstalledSystemMemory GetTempPathW
        GetThreadId K32EnumProcessModules K32GetModuleInformation K32GetProcessMemoryInfo
        OpenThread ReadConsoleW SetFileInformationByHandle WriteConsoleW
        WritePrivateProfileSectionA WritePrivateProfileStructA ClipCursor OpenClipboard
        CloseClipboard EmptyClipboard GetClipboardData SetClipboardData GetWindowRect
        GetUserProfileDirectoryA GetFileVersionInfoA GetFileVersionInfoSizeA",
    ),
    // The C runtime's.
    (
        Fails::Zero,
        "Beep CreateHardLinkA CreateHardLinkW CreatePipe CreateProcessW CreateSemaphoreExW
        CreateSymbolicLinkA CreateSymbolicLinkW CreateThreadpoolTimer CreateThreadpoolWait
        CreateThreadpoolWork DuplicateHandle GetDateFormatW GetDiskFreeSpaceExA GetDiskFreeSpaceExW
        GetDiskFreeSpaceW GetExitCodeProcess GetFileInformationByHandle
        GetNumberOfConsoleInputEvents GetTempFileNameW GetTimeFormatW HeapWalk LCIDToLocaleName
        LockFile PeekConsoleInputA ReadConsoleA ReadConsoleInputA ReadConsoleInputW RemoveDirectoryA
        RemoveDirectoryW SetCurrentDirectoryA SetCurrentDirectoryW SetFileAttributesW SetFileTime
        SystemTimeToFileTime UnlockFile WriteConsoleA",
    ),
    (Fails::Error(NO_MORE_FILES), "Process32First Process32Next"),
    (Fails::With(MINUS_ONE), "GetDynamicTimeZoneInformation"),
    // Their answer is the error: an empty list, no such key or value, no network.
    (
        Fails::Status(NO_MORE_ITEMS),
        "EnumDynamicTimeZoneInformation",
    ),
    (
        Fails::Status(FILE_NOT_FOUND),
        "RegOpenKeyExW RegQueryValueExW",
    ),
    (Fails::Status(NO_NETWORK), "WSAStartup"),
    // The path is empty on a failure; the caller frees the other one's after a failure too.
    (Fails::Cleared(E_FAIL, 4), "SHGetFolderPathW"),
    (Fails::Cleared(E_FAIL, 3), "SHGetKnownFolderPath"),
    (
        Fails::Status(D3DERR_NOTAVAILABLE),
        "D3DXCreateTextureFromFileInMemoryEx D3DXCreateCubeTextureFromFileInMemoryEx
        D3DXCreateVolumeTextureFromFileInMemoryEx D3DXCreateTexture",
    ),
    (Fails::Status(D3DERR_INVALIDCALL), "D3DXCreateFontA"),
    (
        Fails::Status(DXGI_ERROR_UNSUPPORTED),
        "CreateDXGIFactory CreateDXGIFactory1 CreateDXGIFactory2",
    ),
    (Fails::Status(E_NOTIMPL), "GetThreadDescription"),
    (
        Fails::Status(GDIP_NOT_IMPLEMENTED),
        "GdiplusStartup GdipCloneImage GdipCreateBitmapFromGdiDib GdipDisposeImage
        GdipGetImageEncoders GdipGetImageEncodersSize GdipLoadImageFromFile GdipSaveImageToFile",
    ),
    // FALSE, NULL, no key or an unknown drive, and no last error by their documentation.
    (
        Fails::Status(0),
        "GetOpenFileNameA GetSaveFileNameA StackWalk MapVirtualKeyExA ToUnicodeEx
        VerQueryValueA GetDriveTypeW",
    ),
    (
        Fails::Nothing,
        "GdipFree CloseThreadpoolTimer CloseThreadpoolWait CloseThreadpoolWork SetThreadpoolTimer
        SetThreadpoolWait SubmitThreadpoolWork WaitForThreadpoolTimerCallbacks
        WaitForThreadpoolWorkCallbacks FreeLibraryWhenCallbackReturns",
    ),
    // They have no value for a failure: SymSetOptions answers the options in force, ShowWindow
    // whether the window was shown, SendMessageA what the receiver says. The documentation of the
    // last four, if there is any, names no failure.
    (
        Fails::Nothing,
        "SymSetOptions ShowWindow SendMessageA GdipAlloc DelayLoadFailureHook ResolveDelayLoadedAPI
        VerifyConsoleIoHandle",
    ),
];
fn nobody(name: &str) -> Option<Fails> {
    let row = |(_, names): &&(Fails, &str)| names.split_whitespace().any(|n| n == name);
    NOBODY.iter().find(row).map(|r| r.0)
}

/// The answer to a call of `name` that nobody answers.
pub fn unanswered(e: &mut Engine, name: &str, esp: u32, back: u32) -> u32 {
    let (what, eax, last) = match nobody(name) {
        Some(Fails::Zero) => ("-", 0, Some(NOT_IMPLEMENTED)),
        Some(Fails::Error(n)) => ("-", 0, Some(n)),
        Some(Fails::With(eax)) => ("-", eax, Some(NOT_IMPLEMENTED)),
        Some(Fails::Status(eax)) => ("-", eax, None),
        Some(Fails::Cleared(eax, word)) => {
            let to = Words(esp).at(e, word);
            if to != 0 {
                e.mem.set_u32(to, 0);
            }
            ("-", eax, None)
        }
        Some(Fails::Nothing) => ("-", 0, None),
        None => ("not in the table", 0, None),
    };
    if let Some(n) = last {
        error(e, n);
    }
    log(back, name, what, eax, last);
    eax
}
/// The answer to a call with arguments that are not provided; None if the call is to be made.
pub fn before(e: &mut Engine, check: Check, name: &str, esp: u32, back: u32) -> Option<u32> {
    if !ANSWERS.load(Relaxed) {
        return None;
    }
    let r = check(e, &Words(esp))?;
    if let Some(n) = r.error {
        error(e, n);
    }
    log(back, name, &r.what, r.eax, r.error);
    Some(r.eax)
}
/// Logs what the engine's DirectInput refuses and Windows may not. `at`: the method or the import's
/// place; `w`: the words it was given.
#[cold]
pub fn direct_input(e: &Engine, at: u32, back: u32, w: &[u32], answer: u32) {
    const NO_AGGREGATION: u32 = 0x8004_0110;
    // The game's own calls are not a plugin's.
    if TEXT.contains(&back) {
        return;
    }
    let interface = |slot: u32| dinput::DIRECT_INPUT_CODE + 4 * slot;
    let device = |slot: u32| dinput::DEVICE_CODE + 4 * slot;
    // `DIEDFL_`: attached only, force feedback, aliases, phantoms, hidden.
    let odd_flags = |flags: u32| flags & !0x7_0101 != 0;
    let (name, what) = match (answer, w) {
        (NO_AGGREGATION, [.., outer]) if at == DIRECT_INPUT_PLACE => {
            ("DirectInput8Create", format!("outer {outer:#x}"))
        }
        (NO_AGGREGATION, [_, _, _, outer]) if at == interface(3) => {
            ("DirectInput8A.CreateDevice", format!("outer {outer:#x}"))
        }
        (dinput::DIERR_INVALIDPARAM, [.., flags]) if at == interface(4) && odd_flags(*flags) => {
            ("DirectInput8A.EnumDevices", format!("flags {flags:#x}"))
        }
        (dinput::DIERR_UNSUPPORTED, [_, property, _]) if at == device(6) => (
            "DirectInputDevice8A.SetProperty",
            format!("property {property:#x}"),
        ),
        (dinput::DIERR_INVALIDPARAM, [_, format]) if at == device(11) => (
            "DirectInputDevice8A.SetDataFormat",
            format!("{} bytes", e.mem.u32(format + 0xc)),
        ),
        (dinput::DIERR_UNSUPPORTED, [_, _]) if at == device(12) => (
            "DirectInputDevice8A.SetEventNotification",
            "an event".to_owned(),
        ),
        _ => return,
    };
    log(back, name, &what, answer, None);
}

// ---- the log ----
type Seen = BTreeMap<[String; 3], u64>;
static SEEN: Mutex<Seen> = Mutex::new(BTreeMap::new());
/// Different lines at most; what comes after counts under one argument.
const LINES: usize = 400;

fn log(back: u32, function: &str, what: &str, eax: u32, error: Option<u32>) {
    let plugin = module_at(back).map_or_else(|| place(back), |m| m.name.clone());
    let what = what.replace(['|', '\r', '\n'], "?");
    let mut key = [plugin, function.to_owned(), what];
    let n = {
        let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
        if seen.len() >= LINES && !seen.contains_key(&key) {
            key[2] = "(more)".to_owned();
        }
        let n = seen.entry(key.clone()).or_insert(0);
        *n += 1;
        *n
    };
    if !shown(n) {
        return;
    }
    let last = error.map_or(String::new(), |n| format!(" error {n}"));
    eprintln!(
        "script extender: unsupported call | {} | answer {eax:#x}{last} | count {n}",
        key.join(" | ")
    );
}
/// 1, 10, 100, ...
fn shown(mut n: u64) -> bool {
    while n % 10 == 0 && n > 0 {
        n /= 10;
    }
    n == 1
}
/// The totals. Also from the handler of a fault, so it does not wait for the list.
fn totals() {
    let Ok(seen) = SEEN.try_lock() else { return };
    for (key, n) in seen.iter().filter(|(_, n)| **n > 1) {
        eprintln!(
            "script extender: unsupported call | {} | total {n}",
            key.join(" | ")
        );
    }
}
/// How often `function` was refused, by DLL and argument.
#[cfg(test)]
pub fn refused(function: &str) -> Vec<(String, String, u64)> {
    let seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    seen.iter()
        .filter(|([_, f, _], _)| f == function)
        .map(|([plugin, _, what], n)| (plugin.clone(), what.clone(), *n))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::x86::pop_of;
    use super::*;

    #[test]
    fn every_function_without_an_answer_stands_in_one_row() {
        let mut names: Vec<&str> = NOBODY
            .iter()
            .flat_map(|(_, names)| names.split_whitespace())
            .collect();
        let all = names.len();
        for name in &names {
            assert!(pop_of(name).is_some(), "{name}: its words are not known");
            assert!(check(name).is_none(), "{name} is in both tables");
        }
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all, "a name stands twice");
    }

    #[test]
    fn a_line_comes_at_the_first_call_and_at_powers_of_ten() {
        let lines: Vec<u64> = (0..=2000).filter(|&n| shown(n)).collect();
        assert_eq!(lines, [1, 10, 100, 1000]);
    }
}
