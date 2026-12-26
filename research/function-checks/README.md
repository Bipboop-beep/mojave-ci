# Batches to check against the original

Every function of the original program has a version written by hand in
`crates/engine-typed/src`, and some of them have mistakes. Here are 3,512 of them
in 72 batches, from the parts where players notice a mistake first: menus, combat,
and quests with their scripts. A batch is what you claim and what one pull
request covers. We may add other parts later.

Left out are the functions that [the comparison](../original-check/functions.tsv) already runs
and the ones that somebody has read for
[#40](https://github.com/phase-1ne/mojave-ci/issues/40).

You need your own `FalloutNV.exe` (1.4.0.525) and a disassembler such as Ghidra,
and you should be comfortable reading x86 code.

## Claim a batch

1. **Pick one** from the tables below. Search the
   [issues](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22Check%3A%22)
   for its ID to see that it's free.
2. **Claim it** with an issue titled `Check: <batch ID>`, for example
   `Check: menus-01`, that says `Claiming this`. The first claim wins. You can have
   up to three batches claimed at a time.
3. **A claim lapses** after 30 days without news. Anyone may then take the batch
   over with a comment on its issue.

We keep working on this code ourselves and don't hold anything back for a claim,
so work from the current `main`.

## Check it

`grep '^menus-01' research/function-checks/functions.tsv` lists the functions of
a batch. Read each one in the original from entry to return and compare it with
ours: which values it reads and in what order, what it passes to other functions,
what it writes and what it returns.

- **Something differs?** Fix it in a commit of its own, with a test that fails
  without the fix. Rounding and NaN differences belong in the same pull request.
- **The original does something odd?** Leave it.
  [MCI 1.0 behaves like the original](../../CONTRIBUTING.md#changes-to-the-games-behavior),
  bugs included.

## Send the result

- **Open one pull request for the whole batch**, once it's finished. Put the batch
  ID in the title and `Closes #<your claim's issue>` in the description.
- **A fix changes the engine**, so follow
  [Changes to the game's behavior](../../CONTRIBUTING.md#changes-to-the-games-behavior):
  rerun the comparisons, or say in the pull request that you can't run the
  original.
- **List every function of the batch** in the description as matching, fixed or not
  checked. The ones that match are as useful to us as the fixes.
- **Nothing to fix?** Post the list on your claim's issue instead. You don't need
  a pull request.
- **Leave this folder as it is.** We mark finished batches here.

If you can't fix something, post the address on your claim's issue, with what the
original does and what ours does. That helps too.

## Menus

Files are in `crates/engine-typed/src/interface`.

| Batch | What it's about | Functions | Files | State |
| --- | --- | ---: | --- | --- |
| menus-01 | Bartering and repair | 73 | `barter_menu`, `repair_menu`, `repair_services_menu` | |
| menus-02 | Inventory, quantities and hotkeys | 81 | `inventory_dialog`, `item_mod_menu`, `quantity_menu`, `hotkeys_wheel` | |
| menus-03 | Conversations | 71 | `menutopic`, `dialogue_item`, `dialogue_response`, `dialogue_run`, `conversation` | |
| menus-04 | V.A.T.S., lock picking, terminals and the companion wheel | 65 | `vatsmenu`, `vats_effects`, `lock_pick_menu`, `terminal`, `companion_wheel_menu` | |
| menus-05 | Caravan | 56 | `caravan_menu`, `caravan_menu_play` | |
| menus-06 | Blackjack, roulette and slot machines | 55 | `blackjack_menu`, `roulette_menu`, `slotmachinemenu` | |
| menus-07 | Stats, skills and traits | 42 | `stats_menu` 00406db0–007df1d0 | |
| menus-08 | Stats, skills and traits | 42 | `stats_menu` 007df230–007e16d0 | |
| menus-09 | Stats, skills and traits | 25 | `skills`, `traitmenu`, `traitselectmenu`, `lovetestermenu` | |
| menus-10 | Map | 46 | `map_menu` 007312e0–007a54d0 | |
| menus-11 | Map | 45 | `map_menu` 007a5700–007a86e0 | |
| menus-12 | Map | 70 | `map_menu_p2`, `map_menu_p3`, `map_menu_updates` | |
| menus-13 | HUD, Pip-Boy and messages | 75 | `hud_main_menu`, `pipboy`, `messagemenu`, `tutorialmenu`, `recipemenu`, `sleepwaitmenu`, `surgery_menu`, `book`, `option_list`, `item_list_box` | |
| menus-14 | Start, loading and character menus | 33 | `startmenu_p2`, `loading_menu` | |
| menus-15 | Start, loading and character menus | 68 | `character_menus`, `character_preview` | |
| menus-16 | Name entry, credits and the console | 23 | `player_name_entry_menu`, `credits`, `credits_image`, `credits_root`, `preview_scene`, `menu_console`, `console_input` | |
| menus-17 | Lists and selection | 67 | `menu_lists` | |
| menus-18 | Lists and selection | 41 | `menu_selection` 007269d0–00787260 | |
| menus-19 | Lists and selection | 40 | `menu_selection` 00787600–007d3620 | |
| menus-20 | Lists and selection | 48 | `menu_navigation` 0070b8f0–007a8ab0 | |
| menus-21 | Lists and selection | 47 | `menu_navigation` 007aa110–007ffdb0 | |
| menus-22 | Menu manager | 56 | `menu_manager` | |
| menus-23 | Menu manager | 45 | `menu_manager_p2` 00721060–00723ff0 | |
| menus-24 | Menu manager | 45 | `menu_manager_p2` 00724020–00726b40 | |
| menus-25 | Menu manager | 46 | `interface_manager`, `interface_manager_p2` | |

## Combat

Files are in `crates/engine-typed/src/ai`.

| Batch | What it's about | Functions | Files | State |
| --- | --- | ---: | --- | --- |
| combat-01 | Projectiles and explosions | 18 | `continuousbeamprojectile`, `explosion`, `flameprojectile`, `missileprojectile` | |
| combat-02 | Projectiles and explosions | 39 | `projectile` 009bb970–009c1b70 | |
| combat-03 | Projectiles and explosions | 38 | `projectile` 009c20e0–009c6440 | |
| combat-04 | Projectiles and explosions | 69 | `run_009b30b0`, `run_009b36f0`, `run_009b7a20`, `run_009b88e0`, `run_009ba550`, `run_009baee0`, `run_009bb940` | |
| combat-05 | Hits, limbs and ammunition | 54 | `melee`, `actor_melee`, `actor_ammo`, `actor_limbs`, `actor_dismember` | |
| combat-06 | Hits, limbs and ammunition | 41 | `vats`, `actor_life_state` | |
| combat-07 | Detection and factions | 63 | `actor_p2_sight`, `actor_alert`, `actor_factions`, `actor_reactions`, `combat_utilities/facing` | |
| combat-08 | Detection and factions | 36 | `combat_utilities/los`, `combat_utilities/projection`, `combat_utilities/sectors` | |
| combat-09 | Combat decisions | 68 | `combat_decisions` | |
| combat-10 | Combat decisions | 46 | `combat_actions`, `combat_state_arrays`, `combatstate`, `combatworldstate`, `combattargetmap`, `combat_threat_map` | |
| combat-11 | Combat procedures | 44 | `combat_procedures` 00985800–009b5770 | |
| combat-12 | Combat procedures | 43 | `combat_procedures` 009cb890–009f9840 | |
| combat-13 | Combat behavior | 43 | `combat_behavior` 006ec0d0–0097abd0 | |
| combat-14 | Combat behavior | 42 | `combat_behavior` 0097ae00–009948f0 | |
| combat-15 | Combat behavior | 42 | `combat_behavior` 009949a0–009f7230 | |
| combat-16 | Combat groups | 52 | `combat_groups` 009859c0–009b2e90 | |
| combat-17 | Combat groups | 51 | `combat_groups` 009b3080–009f8f60 | |
| combat-18 | Combat groups | 53 | `combat_group_strategy`, `combat_roster` | |
| combat-19 | Combat groups | 42 | `combat_coordination` 008c84c0–009a1400 | |
| combat-20 | Combat groups | 41 | `combat_coordination` 009eb660–009f6340 | |

## Quests and scripts

Files are in `crates/engine-typed/src/scripts` or `crates/engine-typed/src/forms`.
`functions.tsv` has the full path.

| Batch | What it's about | Functions | Files | State |
| --- | --- | ---: | --- | --- |
| quests-01 | Quests and objectives | 72 | `quest`, `quest_stages`, `quest_state`, `quest_records`, `quest_log`, `bgsquestobjective`, `challenge` | |
| quests-02 | Quest commands | 72 | `quest_commands`, `reputation_commands`, `faction_commands`, `reputation` | |
| quests-03 | Topics and dialogue choices | 67 | `dialogue`, `messages`, `topic_info`, `topic_conversation`, `dialogue_selection`, `skill_topic`, `scene_info`, `packagedatadialogue`, `bgsnote` | |
| quests-04 | Conditions | 20 | `condition` | |
| quests-05 | Conditions | 43 | `conditions` 0059bfa0–0059e420 | |
| quests-06 | Conditions | 42 | `conditions` 0059e490–005a0260 | |
| quests-07 | Conditions | 42 | `conditions` 005a02f0–005a29d0 | |
| quests-08 | Conditions | 53 | `conditions_p2` | |
| quests-09 | Conditions | 43 | `conditions_p2b` | |
| quests-10 | Commands that ask for a condition | 55 | `command_conditions` 005b4b20–005c76d0 | |
| quests-11 | Commands that ask for a condition | 54 | `command_conditions` 005c7730–005d4b40 | |
| quests-12 | Commands that ask for a condition | 54 | `command_conditions` 005d4c40–005dea80 | |
| quests-13 | Running scripts | 30 | `run`, `run_manager`, `expression`, `value`, `numbers` | |
| quests-14 | Running scripts | 58 | `tesscript` | |
| quests-15 | Running scripts | 32 | `tesscriptcompiler` | |
| quests-16 | Gameplay and reference commands | 50 | `gameplay_commands` | |
| quests-17 | Gameplay and reference commands | 50 | `reference_commands` | |
| quests-18 | Gameplay and reference commands | 41 | `command_queries` 005b4be0–005bbe10 | |
| quests-19 | Gameplay and reference commands | 40 | `command_queries` 005bbec0–005e02b0 | |
| quests-20 | Other script commands | 70 | `commands`, `commands/a` | |
| quests-21 | Other script commands | 65 | `commands/b`, `commands/c`, `script_commands_p7` | |
| quests-22 | Other script commands | 60 | `script_functions_p2`, `script_functions_p7` | |
| quests-23 | Other script commands | 60 | `parameter_commands`, `menu_commands`, `ik_commands` | |
| quests-24 | Perks | 13 | `perk` | |
| quests-25 | Perks | 36 | `entry_conditions` 0058e250–00604250 | |
| quests-26 | Perks | 35 | `entry_conditions` 006044e0–00862430 | |
| quests-27 | Perks | 25 | `entry_point_function`, `bgs_entry_point`, `entry_list_lookup` | |
