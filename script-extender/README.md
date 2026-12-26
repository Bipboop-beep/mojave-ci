# The script extender mode (experimental)

`nv-viewer-se` runs the game as `nv-viewer` does, with the player's own xNVSE and its 32-bit plugin
DLLs loaded. The DLLs are not rewritten: their x86 code, and the game functions they change, run
translated to 64-bit code over the engine's memory. Everything else stays the engine's own code.

Linux on x86-64 only. On every other system the program says so and ends with status 2.

## What the player supplies

| What | Where |
|---|---|
| GOG's FalloutNV.exe 1.4.0.525 (English) | the game's folder. Steam's copy is encrypted and is refused |
| xNVSE | `nvse_1_4.dll` in the game's folder |
| the plugins | `Data/NVSE/Plugins` |
| Wine's 32-bit Windows files | the system's Wine package, or the folder named in `MOJAVE_CI_SE_RUNTIME` |
| objdump | the system's package binutils |

`nv-viewer-se GAME_FOLDER` starts the game. With `--check` it only looks for these, except the
plugins: a start says in the log which of them were loaded. What is missing is said in one line
before the game starts. The program keeps two kinds of files of its own in
`machine/script-extender` in MCI's folder: what it has worked out about the game's functions, and short-lived
input for objdump.

## How it differs from nv-viewer

- The game's threads run one at a time by default. `NV_THREADS=real` opts into experimental
  parallel execution with a render thread (`NV_RENDER_THREAD=0` disables the render thread).
  If a plugin patches a game function during play, a thread already in the game's code can go on calling
  the old function until its next call into a plugin or its next Windows call that takes the engine's lock. If the
  engine registers a late function of its own (Direct3D's, for example) at the moment another thread takes a patch
  or loads a DLL, one of the two can miss the other's for the rest of the session, or stop. A patch written in two
  steps can be seen half. A thread that enters a function while another takes a patch of it can still call it the way
  that was right before, and an exception the patch throws is then lost. Use disposable saves for tests.
- None of MCI's fixes is on, whatever the settings say.
- The engine's extra helper threads are off: mods change functions for the threads the game has. `NV_PAR_RENDER`,
  `NV_PAR_TASKS` and `NV_PAR_BONES` are refused, and so is a value of `NV_THREADS` with more in it than `real`.
- When the player quits, the game ends where it would start to take itself apart, as `bFastExit` of New Vegas
  Tick Fix does. Settings changed in the game's menu are written first. The original writes its settings once more
  at the end; that is left out.
- Of the game program's own code it changes one place: a call in `crates/host`
  (`set_after_static_init`), which does nothing in `nv-viewer`.

## Measured

On 2026-12-25 with the prototype this was made from: xNVSE 6.4.8, the Viva New Vegas base list, one place in the game,
on a Ryzen 7 3700U laptop, with a test clock and no sound. The program was an unpacked copy without the
flag for large addresses, which GOG's has. Middle of 16 timings of 60 frames each:

| Run | Time a frame |
|---|---|
| the game alone | 58.2 ms |
| the list without its DLLs and without `Unofficial Patch NVSE Plus.esp` (with it and no DLLs the game crashed here) | 58.4 ms |
| the list with 31 DLLs | 64.5 ms (1.11 times the game alone) |

The port in this folder was tried the same day on the same laptop with GOG's program, the real clock and a
window. Sound was on at volume 0; nobody listened to it. The list with its 31 DLLs started through `play.sh`,
loaded the save of the run before, walked, saved and quit from the game with status 0. This full round ran once
with the final code. Quitting from the main menu was not tried with it.

On 2026-12-26 the threads were compared on the same laptop, with the 31 DLLs, the real clock, one save and one key
route. Middle frame time in ms, two runs each, taken in turn:

| Threads | Doc Mitchell's house | Goodsprings, standing | Goodsprings, walking |
|---|---|---|---|
| one at a time, before the translator could be shared | 40.5, 41.5 | 82.9, 84.9 | 78.4, 77.4 |
| one at a time (the default) | 44.3, 43.0 | 84.5, 84.5 | 78.0, 80.0 |
| `NV_THREADS=real` | 20.7, 25.4 | 37.6, 38.4 | 32.8, 35.4 |

The first two rows differ in the house by chance: each number is from 370 frames. Over 2,000 frames each, the
translator from before took 43.5 and 43.2 ms there, the default 40.3 and 38.5. With a test clock, where every run does
the same work, it was 39.9 and 38.1 against 39.5 and 39.4 on average, with 0.3 % more instructions.

With a test clock, the first two gave the same saves, plugin logs and settings, byte for byte. With `NV_THREADS=real`
a scripted walk of 20 minutes outdoors, with 14 jumps over the map, 5 saves and 4 loads, ran without a stall. It was
done once, and nobody listened to the sound. In another run with `NV_THREADS=real` one loading stood 61 seconds in one
frame and then went on; why is not known.

## Threads

With `NV_THREADS=real`, several game threads can enter a DLL at once. They share the following state:

| Shared | Rule |
|---|---|
| translated code, and the table that leads to it | code is written once and never moved; its table word is set after it is complete. A jump between two pieces is turned with one aligned write |
| the translator's own lists | one lock. No lock of the game, a plugin or Windows is taken under it, and it is never held while their code runs |
| code that a DLL changes while others run it | the page is write-protected; the write itself marks it. A thread looks at that mark at each entry and takes the change before it goes on. The other threads learn of it at their next entry |
| the functions the engine calls | installed by the engine's own way for all threads (`Engine::register`) |
| Windows calls | through the game's import table, with the engine's own locks. Loading a DLL has a lock of its own, as Windows' loader |
| locks, one-time functions, lists and the heap in `nt.c` | the processor's locked instructions |
| the x86 stack, the thread block, registers, the last error | each thread has its own |

With one thread at a time, a second caller of a one-time function and a second `LoadLibrary` now wait for the first, as
on Windows; before, they were let through.

`src/bridge/tests.rs` runs translation, turned jumps, changed code, locks, lists and the heap from six threads. It passed
90 of 90 times. With the translator from before, an earlier form of the test failed 7 of 7 (wrong results, or a crash).

## Counting what the plugins do

`NV_SE_CALLS=FILE` writes once a second, for each DLL that did something, a line with tabs between. FILE is a full
path to an ordinary file on a local disk: anything else can hold up the end of the game.

| Column | What |
|---|---|
| `time_s`, `frame` | seconds since the start, the frame |
| `plugin` | the DLL; `(game functions)` are game functions that a mod changed inside, without a DLL to name; `(other DLLs)` are those that could not be loaded, and all after the 126th |
| `calls` | entries from the engine into the DLL, or into a game function that it changed |
| `pieces` | translation attempts, including retranslations |
| `windows_calls` | Windows calls answered at the bridge, excluding cached answers. What `nt.c` does by itself is not counted, what it passes on (a critical section, say) counts for `nt.dll` |
| `unknown` | instructions left out of a translation, reached or not. A healthy run has about a thousand in all, 391 of them xNVSE's: no sign of a fault by itself |
| `unanswered` | Windows calls that nobody answers |
| `faults` | faults inside its code |
| `gave_up` | whatever else the bridge had to give up |

`calls` = 0 does not mean that a plugin is idle: what xNVSE or another DLL calls in it, its start and its window
procedures are not counted. And a changed game function counts for its DLL at every entry, whether the hook inside is
reached or not.

Each row covers the interval since the last sample. The counters are read one at a time, so related
events can fall in adjacent intervals. The totals (marked `total`) use the last sample taken during
shutdown. A run ended from outside by a signal (a time limit, `kill`) has no totals: add up the rows, which can miss
up to the last second. A crash or blocked writer can leave the file incomplete too. The game log also records the
first failure of each kind for each DLL. A modified game function is attributed by looking for
a changed jump or call to a DLL. This estimate can mistake data for a transfer instruction.

## Not safe or not known yet

- A plugin is a program with the player's rights. Nothing here confines it.
- A plugin's own error can end the game. So can a Windows call that is not provided; one whose argument size is
  known is answered with 0 and the game goes on. The log names both.
- Memory that plugins give back is not used again. A long session may run out of it; none was tried.
- 256 threads in one session at most, the ones that ended included.
- `DepthResolve.dll` ends the game: it needs a function of the graphics driver that MCI does not have.
- Files that plugins write (logs, settings) are gone when the game ends. Saves and `FalloutPrefs.ini` are kept.
- The game's own clean-up at the end is left out: a plugin that saves something only there, or when its DLL is
  unloaded, does not get to it.
- A start can stop with "would block forever" in the log, at once or after a minute: then start again. It was
  seen three times on 2026-12-25. `waits.rs` is made against its cause, which was read in the code and not
  watched. That it cures it is not proven.
- With `NV_THREADS=real` the fixes that MCI's normal play has for threads side by side are off, as all fixes are here.
  One of them, `NV_SCRIPTS_AFTER_AI_TASKS`, keeps scripts and the physics step apart; without it the game can freeze.
  It was not seen in the runs above.
- Never tried: other lists and plugin versions, other graphics cards, other versions of Wine
  (used: 11.23).

## The files

- `src/checks.rs`, `src/play.rs`: what a start needs, and the frame loop.
- `src/bridge`: `x86.rs` loads the DLLs and passes calls in both directions, `jit.rs` translates,
  `win.rs` answers Windows calls, `listing.rs` asks objdump.
- `nt/nt.c`: a small 32-bit helper DLL. `build.rs` builds it with `i686-w64-mingw32-gcc`.
- `src/tables`: how the game's functions take their arguments. `conv.txt` comes from
  [fnv_decomp](https://github.com/momusdigital/fnv_decomp) (CC0); the names are left out. `code_pops.txt` comes from the game's
  own `ret` instructions, `native_words.txt`, `takes_this.txt` and `raw.txt` from this engine's declarations and
  code, `pops.txt` and `com.txt` from the headers and libraries of mingw-w64.
