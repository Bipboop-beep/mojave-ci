# Split of crates/engine-typed/src/ai/detailed_paths.rs

### detailed_paths

89 items, about 1832 lines.

- 009dff40 detailed_actor_path_handler
- 009e0190 construct_with_path
- 009e03e0 destroy_body
- 009e0470 init
- 009e0a00 update
- 009e1d50 update_while_player_waits
- 009e32f0 get_move_delta
- 009e3360 force_move_mode
- 009e3380 handle_previous_path_transition
- 009e39c0 clear_movement
- 009e8b50 print_current_status
- 009e8f80 save_game
- 009e9390 load_game
- 009e9760 init_load_game

### tether

30 items, about 1121 lines.

- 009e27e0 read_tether_distances
- 009e2830 get_distance_traveled
- 009e2860 get_distance_remaining
- 009e28a0 get_percent_traveled
- 009e2900 compute_approximate_location
- 009e3110 compute_path_passes_through_players_area
- 009e3520 forward_move_delta
- 009e3560 move_toward_tether
- 009e3990 get_next_tether_point
- 009e3a70 get_next_node_location
- 009e3b60 get_node_location
- 009e3c00 update_tether_position
- 009e3d50 advance_tether
- 009e6ba0 set_wait_for_updated_path
- 009e77d0 set_initial_tether

### turning

46 items, about 1069 lines.

- 009e0930 init_rotation_only
- 009e16e0 no_path_update
- 009e2aa0 blend_run_direction
- 009e4450 compute_heading_and_looking
- 009e4800 turn_toward_heading
- 009e4c60 update_looking
- 009e7550 check_for_end_rotate
- 009e7610 init_rotation_mode
- 009e7d70 update_rotation

### avoidance

53 items, about 1560 lines.

- 009e20c0 handle_door_opening
- 009e22d0 is_door_in_path
- 009e2a80 is_waiting_for_avoidance
- 009e3be0 is_movement_blocked
- 009e4cf0 check_blocked
- 009e5480 clear_blocked
- 009e5690 find_blocking_actors
- 009e5ae0 needs_avoidance
- 009e68c0 end_avoidance
- 009e6900 actor_in_the_way
- 009e71b0 avoid_initial_nodes
- 009e8690 handle_deleted_reference
