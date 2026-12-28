# Splitting the platform layer without losing plugin calls

A plugin can ask for a Windows function by name, or take an address
from a device. Rust can build the game even if the answer changes.
This is the order of the eleven plans and the list of things to check
against the game before the split (`7e891e9021`, FRO-295).

## Which step goes first

The plan numbers identify sets of files. Read each table from top to
bottom. Steps are numbered within a plan. The two tables can proceed
independently. In each step A adds a test while the code is still in
place. B moves it. Show the test catching a change, undo the change
and compare the results before and after the move. Keep each public
path, registration, address and family.

### Platform (`crates/engine-platform`)

| Plan | Files or subject | Steps in order |
| --- | --- | --- |
| 5 | Import and exit hook order | 12 A |
| 4 | File names and DirectSound | 1, 4, 2, 3, 5, 6, 7 |
| 5 | Settings, machine table, registration and shutdown | 1–11, 12 B |
| 6 | Processes, windows and devices | 2, 14, 4, 5, 8, 7, 6, 3, 9, 13, 10, 1, 11, 12, 15, 16, 17, 18 |
| 3 | Window event values | 2 |
| 2 | Direct3D recording, forwarding and windows | 1, 3, 2, 4–11 |
| 1 | Video, Direct3D entry points and backend | 1–7 |
| 3 | Resources, D3DX, DirectInput and DirectShow | 1, 4, 5, 3, 6, 7, 8, 9 |

* Plans 4 and 5 share `files.rs`. Use the same test for `?` before a
  dot in step 2 of plan 4 and step 1 of plan 5. Check the declaration
  in that file again at step 4 of plan 5.
* Keep `imports_keep_their_order` in `lib.rs`. Move the extended
  `the_saves_flush_runs_before_the_caches` with shutdown in 12 B.
  Ordinary hooks run in registration order, then late hooks in theirs.
  The repeat runs only the ordinary ones.
* Finish the changes to `machine_table.rs` and `lib.rs` before plan 6
  touches the calendar and its callers. Finish the window converters
  before the geometry in plan 2 and the query and window work before
  plan 1 uses the backend.

### Graphics (`crates/d3d9-wgpu`)

| Plan | Files or subject | Steps in order |
| --- | --- | --- |
| 10 | Frame and related integration tests | 1–18 |
| 11 | Window and sun shadow integration tests | 1–7 |
| 7 | Tools, replay and cache | 1–8, 12, 11, 9, 10, 13 |
| 8 | Renderer | 1–17 |
| 9 | Presentation, state and sun shadows | 1–8 |

Plan 10 moves two tests before step 13 A of plan 8 extends them.
Edit them in their new homes under `tests/frame/`.

| Test | Step in plan 10 | File |
| --- | --- | --- |
| `a_clear_reads_the_viewport_and_scissor_set_before_it` | 10 | `coverage.rs` |
| `a_native_chunk_hands_over_every_state_it_carries` | 13 | `records.rs` |

Check the frame tests' cache envelope again in plan 7, then the
callers of `cache::hash` and the replay names in plan 8. Keep the
pixel checks running on a graphics card.

[The build script](../../crates/d3d9-wgpu/build.rs) includes source
paths and contents under `src` in the pipeline cache name. Moving a
Rust test there changes it. Moving a test under `tests` leaves it alone.
A cache can carry over at most three builds in a row. Review plans 7,
8 and 9 separately and put their source changes in the same build for
players. Measure the first start separately from warm starts.

## What script extender mode uses

[Run the extra Linux tests](../../CONTRIBUTING.md) for the separate
workspace, including the name and device lookups.

```sh
cargo test --locked --manifest-path script-extender/Cargo.toml
```

An exchange of two implementations under unchanged names can pass.
For each move, call the function through its name or address and check
a result that distinguishes it from its neighbours. After each full
track, check a real session with xNVSE and plugins.

### Windows functions

The [core](../../crates/engine-core/src/units/platform.rs) supplies
`imports`. The [platform layer](../../crates/engine-platform/src/lib.rs)
re-exports it and supplies `layer_imports`. The local `imports` in that
second file runs only in its unit tests. The order test compares all
DLL and export names in sequence. The 67 core entries come first,
then 140 layer entries, 6 shader entries on Windows or 2 elsewhere,
then 11 `GalaxyWrp.dll` aliases of the Steam functions.

The game registers the first match for a DLL and export. The script
extender's name lookup takes the last match regardless of DLL.
`XINPUT1_3.dll` and `WSOCK32.dll` both use `#2` and `#3` for different
functions. Neither ordinal is among the 31 names it asks for directly.
A missing name in this list can stop play.

| Name | DLL | Handler |
| --- | --- | --- |
| `CloseHandle` | `KERNEL32.dll` | core `close_handle` |
| `CreateDirectoryA` | `KERNEL32.dll` | platform `files::create_directory_a` |
| `CreateEventA` | `KERNEL32.dll` | core `create_event_a` |
| `CreateFileA` | `KERNEL32.dll` | platform `files::create_file_a` |
| `DeleteCriticalSection` | `KERNEL32.dll` | core `critical_section_reset` |
| `DeleteFileA` | `KERNEL32.dll` | platform `files::delete_file_a` |
| `EnterCriticalSection` | `KERNEL32.dll` | core `enter_critical_section` |
| `FindFirstFileA` | `KERNEL32.dll` | platform `files::find_first_file_a` |
| `FindNextFileA` | `KERNEL32.dll` | platform `files::find_next_file_a` |
| `GetAsyncKeyState` | `USER32.dll` | platform `dinput::get_async_key_state` |
| `GetCurrentProcess` | `KERNEL32.dll` | core `get_current_process` |
| `GetCurrentThreadId` | `KERNEL32.dll` | core `get_current_thread_id` |
| `GetFileAttributesA` | `KERNEL32.dll` | platform `files::get_file_attributes_a` |
| `GetFileSizeEx` | `KERNEL32.dll` | platform `files::get_file_size_ex` |
| `GetLastError` | `KERNEL32.dll` | core `get_last_error` |
| `GetSystemTimeAsFileTime` | `KERNEL32.dll` | platform `time::get_system_time_as_file_time` |
| `GetTickCount` | `KERNEL32.dll` | core `get_tick_count` |
| `GetWindowLongA` | `USER32.dll` | platform `window::get_window_long_a` |
| `InitializeCriticalSection` | `KERNEL32.dll` | core `critical_section_reset` |
| `LeaveCriticalSection` | `KERNEL32.dll` | core `leave_critical_section` |
| `MoveFileA` | `KERNEL32.dll` | platform `files::move_file_a` |
| `QueryPerformanceCounter` | `KERNEL32.dll` | core `query_performance_counter` |
| `QueryPerformanceFrequency` | `KERNEL32.dll` | core `query_performance_frequency` |
| `ReadFile` | `KERNEL32.dll` | platform `files::read_file` |
| `SetFilePointer` | `KERNEL32.dll` | platform `files::set_file_pointer` |
| `ShellExecuteA` | `SHELL32.dll` | platform `window::shell_execute_a` |
| `Sleep` | `KERNEL32.dll` | core `sleep` |
| `TryEnterCriticalSection` | `KERNEL32.dll` | core `try_enter_critical_section` |
| `WaitForMultipleObjects` | `KERNEL32.dll` | core `wait_for_multiple_objects` |
| `WaitForSingleObject` | `KERNEL32.dll` | core `wait_for_single_object` |
| `WriteFile` | `KERNEL32.dll` | platform `files::write_file` |

A DLL can also reach the following 97 names through its imports or
`GetProcAddress`. This list overlaps the first. Keep the argument
sizes in [pops.txt](../../script-extender/src/tables/pops.txt) with
the names. Other requests can be answered before this table.
`D3DXAssembleShader`, `D3DXCompileShader`, `D3DXCreateBuffer` and
`D3DXGetShaderConstantTable` are Windows-only entries.

```text
AdjustWindowRect AdjustWindowRectEx CoCreateInstance CoFreeUnusedLibraries
CoInitialize CoInitializeEx CoTaskMemAlloc CoTaskMemFree CoUninitialize
CommandLineToArgvW CompareFileTime CopyFileA CreateDirectoryA CreateEventA
CreateMutexA CreateSemaphoreA CreateThread CreateWindowExA
D3DPERF_SetOptions D3DXCreateCubeTextureFromFileInMemory
D3DXCreateTextureFromFileInMemory D3DXGetImageInfoFromFileInMemory
D3DXGetPixelShaderProfile D3DXGetVertexShaderProfile
D3DXMatrixRotationYawPitchRoll D3DXVec4Transform DefWindowProcA DeleteFileA
DirectInput8Create DispatchMessageA EnumDisplayDevicesA ExitThread
FileTimeToLocalFileTime FileTimeToSystemTime FindClose FindWindowA
GetActiveWindow GetClassLongA GetDoubleClickTime GetExitCodeThread
GetFileSizeEx GetFileType GetFullPathNameA GetLocalTime
GetPrivateProfileIntA GetPrivateProfileStringA GetStockObject
GetSystemMetrics GetSystemTimeAsFileTime GetTickCount GetUserNameA
GlobalMemoryStatus GlobalMemoryStatusEx LoadIconA MoveFileA PeekMessageA
RegCloseKey RegOpenKeyExA RegQueryValueExA RegisterClassA ReleaseSemaphore
ResetEvent ResumeThread SHGetFolderPathA SetEvent SetForegroundWindow
SetThreadIdealProcessor SetThreadPriority SetWindowPos SetWindowTextA Sleep
SuspendThread SwapMouseButton SystemTimeToTzSpecificLocalTime
TranslateMessage WaitForMultipleObjects WaitForSingleObject
WritePrivateProfileStringA _BinkClose@4 _BinkCopyToBufferRect@44
_BinkDoFrame@4 _BinkNextFrame@4 _BinkOpen@8 _BinkOpenDirectSound@4
_BinkPause@8 _BinkSetSoundSystem@8 _BinkWait@4 lstrcatA lstrcpyA mmioAdvance
mmioAscend mmioClose mmioDescend mmioGetInfo mmioOpenA mmioRead timeGetTime
```

### Device addresses

[com.txt](../../script-extender/src/tables/com.txt) gives the method
and the number of words to pop for each address. Read the address as
the base plus four times the slot, starting at slot zero. Keep the
bases, slot order, argument counts and gaps. These are row counts in
that file. Repeated interface names have separate bases.

| Base | Interface or function | Rows |
| --- | --- | --- |
| `7e000000` | DirectInput8A | 11 |
| `7e000100` | DirectInputDevice8A | 32 |
| `7e000400` | DirectSound8 | 12 |
| `7e000500` | DirectSoundBuffer8 | 24 |
| `7e000600` | Listener | 18 |
| `7e000700` | Buffer3D | 21 |
| `7e000780` | Distortion | 5 |
| `7e000800` | GraphBuilder | 18 |
| `7e000880` | MediaControl | 16 |
| `7e000900` | MediaPosition | 18 |
| `7e000980` | BasicAudio | 11 |
| `7e000a00` | MediaEvent | 16 |
| `7e000a80` | Pin | 18 |
| `7e020000` | Direct3D9 | 17 |
| `7e020200` | Direct3DDevice9 | 119 |
| `7e020400` | Direct3DSurface9 | 17 |
| `7e020500` | Direct3DTexture9 | 22 |
| `7e020600` | Direct3DVertexBuffer9 | 14 |
| `7e020680` | Direct3DIndexBuffer9 | 14 |
| `7e020700` | Direct3DVertexShader9 | 5 |
| `7e020740` | Direct3DPixelShader9 | 5 |
| `7e020780` | Direct3DVertexDeclaration9 | 5 |
| `7e0207c0` | NativeDirect3DVertexBuffer9 | 14 |
| `7e020800` | Direct3DQuery9 | 8 |
| `7e020900` | Direct3DCubeTexture9 | 22 |
| `7e020a00` | D3DXBuffer | 5 |
| `7e020a40` | D3DXConstantTable | 27 |
| `7e020b00` | Direct3DTexture9 | 22 |
| `7e020b80` | Direct3DCubeTexture9 | 22 |
| `7e020c00` | Direct3DSurface9 | 17 |
| `7e020f00` | Direct3DCreate9 | 1 |

Of the 576 rows, 330 have a registered method in the Linux check.
The other 246 cover 188 missing methods, 32 Windows-only shader rows
and 26 positions where the native textures and surfaces use methods
from another table. The Windows constant table itself has 20 slots,
seven fewer than its 27 rows. Keep these differences through a move.

An address with no row can stop the game when a DLL calls it. Known
limits include `MediaEvent` slots 16–18 for the extended interface,
the kernel procedures at `7e010000` and NVAPI at `7e040000`.

### Rust paths and members

These are checked when the separate workspace compiles. Keep the
exports used by the tests as well as those used in play.

* `engine_platform` supplies `on_end`, `files::host_path` and `imports`.
  Tests use `dinput::key`, `machine_table::display_part`,
  `DisplayInputs`, `Mode` and `Monitor` in `machine_table`, and the
  following device items.

| Module | Items used by tests |
| --- | --- |
| `d3d9` | `load_adapter_table`, `proc_address`, `D3D_SDK_VERSION`, `D3D9_SLOTS` |
| `d3d9device` | `DEVICE_SLOTS`, `SURFACE_SLOTS`, `TEXTURE_SLOTS` |
| `d3d9query` | `QUERY_SLOTS` |
| `d3d9resource` | `BUFFER_SLOTS`, `SHADER_SLOTS`, `NATIVE_TABLE` |
| `dinput` | `DIRECT_INPUT_SLOTS`, `DEVICE_SLOTS`, `GUID_SYS_KEYBOARD` |
| `dsound` | `load_table`, `fixed_table`, `SOUND_SLOTS`, `BUFFER_SLOTS` |

* `engine_core` supplies `exe::{sections, game_view, imports, fnv1a64}`,
  `real_threads::kernel_guard`, `thread_host::on_main` and
  `units::platform::imports`. Tests also use `exe::Import` and
  `real_threads::start`. The prelude provides `Engine`, `AbiFn`,
  `Ret` (including `eax`, `edx`, `st0` and its default) and `Ptr::addr`.
* On `Engine` keep `call`, `call_stack`, `is_registered`, `map`, `real`,
  `register`, `thread_index`, `tls`, `with_stack` and the kernel's
  `current_directory`, `last_error` and `main_window`. Memory operations
  include `atomic_u32`, `bytes`, `cstr`, `is_mapped`, `u8`, `u16`, `u32`,
  `set_u8`, `set_u16`, `set_u32` and `write`. Tests also use `new`,
  `register_imports`, `start_real_clock`, `vcall`, `mem.alloc`, `mem.map`
  and `mem.set_cstr`.
* `game_folders` supplies `Home::from_process`, `own_folder` and
  `data_folder`. `host` supplies `game_exe`, `check_installation`,
  `test_session::set_extender_plugins`, `set_after_static_init`,
  `player_move::MainEnd`, `end_process`, `run_exit_hooks` and
  `error_status`. On `host::Host` keep `start_with`, `describe`,
  `at_main_end`, `end_if_main_ended`, `set_keys_down`, `mouse`,
  `main_frame`, `repeatable_end`, `engine` and `movement.summary`.
* Settings and logs also use `host::crash_fixes::PARTS`,
  `half_loaded_move::FIX`, `fixes::Choice`,
  `fixes::PART_LOCK_BEFORE_FACE_GEN`, `fixes::SCRIPTS_AFTER_AI_TASKS`,
  `frame_log::FrameLog::from_env`,
  `hitch_log::{HitchLog::from_env, print_line, take_stages}` and
  `report_place::note` under `host`. Tests use `cell_offsets::FIX`,
  `fixes::FIXES` and `fixes::Preset::Vanilla` there too.

### Fixed places in the game

These require a separate check when changing registration, memory
or threading. All addresses and offsets below are hexadecimal.

| Import slot | Use |
| --- | --- |
| `00fdf1c8` | `WaitForSingleObject` |
| `00fdf108` | `WaitForMultipleObjects` |
| `00fdf05c` | `EnterCriticalSection` |
| `00fdf0ec` | `ExitProcess` at shutdown |

The first three have special registrations when threads take turns.
With parallel threads the calls go through the engine's registered
imports. Keep the following game functions and data in place.

| Address | Use |
| --- | --- |
| `006ff620` | End of the game |
| `007d6d70` | Write changed settings |
| `0086a0a0` | Window procedure |
| `011daac0` | Start menu, flags at offset `1a8` |
| `011f35cc` | Controls, key states at offset `18f8` |
| `0126fd98` | Thread local storage index |
| `01187020` | Object with offsets `240` and `248` |

The following 18 calls from DLLs use the game's own instructions.
Some original code also runs from the C runtime at `00ec4000`.

```text
00e910a0 00e88930 0069aee0 0069af10 00453470 00e89250
00e892d0 00e879e0 00a7fd90 00e88780 00e89410 00b98540
00e72c20 00b99a90 006c23c0 006c24d0 006c2550 006c62d0
```

Guest memory has a single host base. Keep these guest ranges free
for script extender mode. The thread index allows 256 threads.

| Range, inclusive | Use |
| --- | --- |
| `01400000–037fffff` | Small allocations, including code |
| `03800000–077fffff` | DLLs |
| `07800000–078fffff` | Private data |
| `07900000–07afffff` | Thread blocks, 8 KiB each |
| `07b00000–07b1ffff` | Stubs |
| `08000000–0bffffff` | Stacks, 256 KiB each |
| `0c000000–0fffffff` | Large allocations |
