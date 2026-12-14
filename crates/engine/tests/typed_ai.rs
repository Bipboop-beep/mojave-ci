use engine as _;

#[path = "typed_ai/actor_state.rs"]
mod actor_state;
#[path = "typed_ai/combat_behavior.rs"]
mod combat_behavior;
#[path = "typed_ai/combat_groups.rs"]
mod combat_groups;
#[path = "typed_ai/combat_procedures.rs"]
mod combat_procedures;
#[path = "typed_ai/combat_roster.rs"]
mod combat_roster;
#[path = "typed_ai/process_actions.rs"]
mod process_actions;
#[path = "typed_ai/process_tasks.rs"]
mod process_tasks;
/// The word the snapshot steps by.
const WORD: u32 = 4;
#[path = "typed_lifecycle/snapshot.rs"]
mod snapshot;
