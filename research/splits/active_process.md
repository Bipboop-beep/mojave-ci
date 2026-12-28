# Split of crates/engine-typed/src/ai/active_process.rs

### active_process

240 items, about 1753 lines.

- 008d98e0 destructor
- 008e4e50 attach_shape_phantom
- 008e51b0 check_for_closed_door
- 008e5730 update_bone_detail
- 009056f0 try_push_path_message

### follow

50 items, about 2116 lines.

- 008e0b00 process_accompany
- 008e0f80 process_follow
- 008f31d0 follow_one_hour
- 008f7070 create_followno_escort
- 00900830 update_followers

### acquire

31 items, about 1226 lines.

- 008da600 clear_acquire_list
- 008e2b00 evaluate_order_acquire_list
- 008e59c0 process_buy_object
- 008ebc60 process_acquire
- 008eebf0 create_weapon_acquire_list

### sleep_and_food

32 items, about 902 lines.

- 008e26e0 process_sleep
- 008e3140 process_eat
- 00904f50 process_sandman

### reactions

30 items, about 1133 lines.

- 008f5480 evaluate_detection
- 008ff350 evaluate_detection_pair
- 008ffe50 react_to_combat_situation
- 009031b0 evaluate_combat_detection_lists

### activation

29 items, about 1808 lines.

- 008e9640 process_activate
- 008f3940 process_activate_one_hour

### frame

90 items, about 2345 lines.

- 008eeec0 update

### alarm

18 items, about 885 lines.

- 008db240 process_attack_target
- 008ecbb0 call_for_help
- 008ecf20 process_alarm
- 008f21f0 recover_stolen_items

### wander

28 items, about 911 lines.

- 008e3dc0 offset_point_randomly
- 008ed420 process_wander
- 008ee3e0 process_ambush_wait
- 008f36c0 wander_one_hour

### detection

49 items, about 835 lines.

- 008e40d0 run_detection
- 008f6180 get_who_detects_me
- 008f62b0 insert_into_detection_list
- 008f6820 get_last_position_detected
- 00903e40 set_actors_detection_event

### travel

32 items, about 1925 lines.

- 008e5e90 process_travel
- 008e7c70 process_back_up

### flee

44 items, about 1693 lines.

- 008db810 process_observe_combat
- 008ddac0 process_flee_non_combat
- 008dddf0 process_flee
- 00903620 update_radiation
- 00904160 clear_avoid_areas
- 00904450 create_avoid_array
- 00904540 process_avoid_area

### escort

28 items, about 2063 lines.

- 008db4f0 process_create_follow
- 008df1e0 should_wait_for_escort_target
- 008dfa10 process_escort
- 008f2610 escort_one_hour

### dialogue

47 items, about 1834 lines.

- 008da420 can_force_greet
- 008e8600 process_dialogue_activate
- 008ec460 process_dialogue
- 00900ff0 set_head_track_target
- 00901200 clear_combat_head_track_target
- 00901460 can_set_action_head_track_target
- 00901800 compute_can_initiate_dialogue_with_npc
- 00904800 check_if_there_someone_talk_with
- 00904c80 compute_allow_sandbox_conversation

### hourly

37 items, about 1174 lines.

- 008eeac0 process_surface_one_hour
- 008f4020 update_process

### weapons

31 items, about 1485 lines.

- 008da2a0 can_attack
- 008f74c0 aim_at_target
- 008f7730 process_use_weapon
- 009037e0 fire_at_object

### save_buffer

27 items, about 992 lines.

- 008fc4f0 save_process_game
- 008fce90 load_process_game
- 008fdbd0 initialize_loaded_process
- 008fe420 revert_process

### game_records

17 items, about 942 lines.

- 008fa630 get_save_size
- 008faa50 save_game
- 008fb330 load_game
- 008fbfd0 init_load_game

### guard

6 items, about 761 lines.

- 00902290 process_guard
- 009026c0 guard_find_intruder
- 00902c80 process_guard_wait_to_attack
- 00904000 notify_guard_about_activation

### item_use

12 items, about 1060 lines.

- 008f9320 process_use_item_at
- 00901c70 process_use_idle_marker
