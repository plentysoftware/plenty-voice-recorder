# Device checks

test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.14s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.86s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.95s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
audio_ctx 0: 53.4 s:  And so my fellow Americans ask not what your country can do for you  ask what you can do for your country.
audio_ctx 678: 57.8 s:  And so my fellow Americans ask not what your country can do for you  ask what you can do for your country.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 111.38s

## Every test

### recorder-2b3ed11da8354807
```

running 76 tests
test export::tests::a_copy_leaves_out_the_place_and_becomes_new ... ok
test export::tests::adding_a_folder ... ok
test export::tests::files_that_arent_ours ... ok
test export::tests::names_of_files_and_folders ... ok
test export::tests::ours_both_ways_and_readable_by_0_20_3s_rules ... ok
test export::tests::todays_files_open ... ok
test format::tests::editing_keeps_the_quality_it_was_made_at ... ok
test format::tests::formats_and_rates ... ok
test format::tests::mp3_and_m4a_bit_rates_follow_the_table ... ok
test format::tests::rates_snap_down_to_one_offered ... ok
test json::tests::forgiving_like_org_json ... ok
test json::tests::overlay_keeps_clears_and_replaces ... ok
test library::tests::deleting_goes_to_the_bin_with_its_sound ... ok
test library::tests::from_another_device ... ok
test library::tests::from_the_server ... ok
test library::tests::ids_from_outside_are_checked ... ok
test library::tests::leaving_plenty_connect ... ok
test library::tests::local_recordings_forget_the_servers_copy ... ok
test library::tests::newest_first_and_next_names ... ok
test library::tests::recovering_what_the_app_was_closed_in_the_middle_of ... ok
test library::tests::rekeying_makes_it_new_and_private ... ok
test library::tests::renaming_names_it ... ok
test library::tests::sent_and_merged ... ok
test library::tests::todays_list_file_reads_as_it_is ... ok
test library::tests::transcripts_grow_a_piece_at_a_time ... ok
test library::tests::written_back_it_reads_the_same_both_ways ... ok
test list::tests::card_lines_and_the_footer ... ok
test list::tests::days_and_groups ... ok
test list::tests::search_tabs_and_sorts ... ok
test merge::tests::both_changed_the_same_detail_this_phone_wins ... ok
test merge::tests::each_phones_change_is_kept ... ok
test merge::tests::no_base_means_this_phones_as_before ... ok
test merge::tests::nothing_changed_here_takes_theirs ... ok
test merge::tests::two_phones_changing_the_transcript_and_the_name_keep_both ... ok
test models::tests::futos_models_are_todays_exactly ... ok
test models::tests::imports_are_checked ... ok
test models::tests::threads_and_the_quick_window ... ok
test models::tests::whats_on_the_phone ... ok
test recording::tests::a_transcript_and_markers_go_as_themselves ... ok
test recording::tests::a_transcript_or_markers_taken_off_are_sent_as_null ... ok
test recording::tests::data_keeps_0_20_3s_order_and_leaves_out_what_it_hasnt ... ok
test recording::tests::details_are_checked_and_unknown_ones_kept ... ok
test recording::tests::durations ... ok
test recording::tests::file_names_stay_in_the_recordings_folder ... ok
test recording::tests::its_kind ... ok
test recording::tests::names_are_one_line_and_not_too_long ... ok
test recording::tests::null_details_read_as_none ... ok
test recording::tests::only_sound_types_we_know_become_file_names ... ok
test recording::tests::only_the_owner_sends_where_it_was_made ... ok
test recording::tests::server_file_references_are_checked ... ok
test recording::tests::the_next_free_name ... ok
test recording::tests::what_was_sent_comes_back_the_same ... ok
test settings::tests::location_is_protected_and_the_model_is_this_phones ... ok
test settings::tests::speeds_and_specs ... ok
test settings::tests::the_rules ... ok
test settings::tests::todays_settings_come_across ... ok
test sync::tests::a_change_says_what_0_20_3_said ... ok
test sync::tests::a_clash_merges_detail_by_detail ... ok
test sync::tests::answers ... ok
test sync::tests::batches_stay_small ... ok
test sync::tests::other_device_records ... ok
test sync::tests::what_goes_up_and_in_what_order ... ok
test takeover::tests::a_phone_that_never_recorded ... ok
test takeover::tests::todays_folder_comes_across ... ok
test transcript::tests::clocks ... ok
test transcript::tests::cutting_moves_the_transcript_and_markers ... ok
test transcript::tests::json_both_ways_and_odd_input ... ok
test transcript::tests::made_up_notes_and_blank_lines_go ... ok
test transcript::tests::plain_and_timed_text ... ok
test transcript::tests::search_finds_what_was_said ... ok
test transcript::tests::subtitles ... ok
test transcript::tests::transcripts_stay_within_their_size ... ok
test transcript::tests::trimming_keeps_only_the_part ... ok
test words::tests::every_word_the_engine_asks_for_is_there ... ok
test words::tests::new_words_never_replace_0_20_4s ... ok
test words::tests::words_fill_and_count ... ok

test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.14s

exit 0
```
### recorder_logic-bd966c77b4eb8033
```

running 27 tests
test bin::tests::deleted_comes_back_with_its_sound_and_empties_after_30_days ... ok
test bin::tests::the_takeovers_entries_go_in_as_they_are ... ok
test connect::tests::a_full_server_is_said_and_the_rest_carries_on ... ok
test connect::tests::sounds_go_first_then_records_then_the_household_comes_down ... ok
test data::tests::a_folder_of_sound_files_both_ways ... ok
test data::tests::settings_file_space_and_backup ... ok
test data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin ... ok
test data::tests::the_zip_goes_out_and_comes_back_in_on_another_phone ... ok
test devices::tests::mine_go_with_their_sound_by_sha_and_arrive_on_the_other_device ... ok
test files::tests::moves_to_the_bin_and_back ... ok
test kept::tests::kept_both_ways ... ok
test models::tests::imports_check_the_file_and_name_it ... ok
test models::tests::room_is_checked_before_downloading ... ok
test models::tests::the_oldest_arm_phones_are_told ... ok
test player::tests::plays_through_at_each_speed_and_ends_at_the_end ... ok
test player::tests::seeking_back_ten_seconds_and_changing_speed_carry_on_from_there ... ok
test player::tests::skipping_silence_shortens_the_quiet_but_the_time_stays_the_recordings ... ok
test session::tests::named_while_recording_too_short_and_discarded ... ok
test session::tests::record_mark_pause_save_in_each_format ... ok
test session::tests::transcription_pieces_know_where_they_are ... ok
test state::tests::a_recording_cut_short_comes_back ... ok
test state::tests::changes_are_kept_and_delete_goes_to_the_bin_with_undo ... ok
test state::tests::trimming_moves_the_transcript_and_markers_and_replacing_bins_the_original ... ok
test takeover::tests::a_new_phone_has_nothing_to_take_over ... ok
test takeover::tests::today_s_folder_comes_across_once ... ok
test transcribe::tests::a_saved_recording_is_cut_queued_and_written_down_in_its_own_time ... ok
test transcribe::tests::stopping_and_deleting_drop_the_pieces ... ok

test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.86s

exit 0
```
### plenty_audio-61e48cd0394ce206
```

running 32 tests
test decode::tests::info_of_a_file ... ok
test decode::tests::junk_isnt_sound ... ok
test decode::tests::reads_our_wav_and_seeks ... ok
test edit::tests::trim_and_cut_across_pieces ... ok
test flac::tests::a_file_cut_short_still_plays ... ok
test flac::tests::crcs_match_flacs ... ok
test flac::tests::frame_numbers_past_127 ... ok
test flac::tests::keeps_a_few_samples ... ok
test flac::tests::keeps_every_sample_mono ... ok
test flac::tests::keeps_every_sample_stereo ... ok
test flac::tests::keeps_loud_square_waves ... ok
test flac::tests::keeps_noise ... ok
test flac::tests::keeps_silence_and_odd_rates ... ok
test flac::tests::smaller_than_wav_for_speech ... ok
test growing::tests::a_failed_download_ends_the_reader_and_a_dropped_reader_stops_the_download ... ok
test growing::tests::gives_up_when_nothing_comes ... ok
test growing::tests::reads_while_it_arrives_and_seeks_back ... ok
test mp3::tests::bit_rates_snap_down ... ok
test mp3::tests::constant_bit_rate_at_the_apps_rates ... ok
test peaks::tests::bars_twenty_a_second ... ok
test resample::tests::keeps_speech_and_drops_whats_too_high ... ok
test resample::tests::the_filter_sums_to_one ... ok
test silence::tests::long_pauses_shrink_short_ones_stay ... ok
test speech::tests::quiet_isnt_transcribed ... ok
test speech::tests::speech_is_cut_at_pauses ... ok
test speech::tests::time_off_is_counted_but_not_transcribed ... ok
test stretch::tests::faster_and_slower_keep_the_pitch ... ok
test stretch::tests::stereo_stays_in_step_and_one_times_passes_through ... ok
test tests::mono_and_times ... ok
test wav::tests::finished_files_and_files_cut_short ... ok
test wav::tests::nothing_odd_is_made ... ok
test wav::tests::the_header_says_whats_in_it ... ok

test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.95s

exit 0
```
### plenty_transcribe-cdc957870d5a2986
```

running 6 tests
test model::tests::a_server_that_sends_it_all_again_and_a_damaged_file ... ok
test model::tests::downloads_through_the_redirect_and_carries_on ... ok
test queue::tests::names_as_0_20_3_writes_them ... ok
test queue::tests::pieces_wait_in_order_and_survive ... ok
test runner::tests::a_model_that_wont_load_leaves_the_pieces ... ok
test runner::tests::pieces_in_order_one_model_load ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

exit 0
```
### whisper_clip-f35a8b071c7ad2e7
```

running 1 test
test futos_model_writes_down_the_clip ... whisper_init_from_file_with_params_no_state: loading model from '/data/local/tmp/plenty/english-39.bin'
whisper_init_with_params_no_state: use gpu    = 0
whisper_init_with_params_no_state: flash attn = 0
whisper_init_with_params_no_state: gpu_device = 0
whisper_init_with_params_no_state: dtw        = 0
whisper_init_with_params_no_state: devices    = 1
whisper_init_with_params_no_state: backends   = 1
whisper_model_load: loading model
whisper_model_load: n_vocab       = 51864
whisper_model_load: n_audio_ctx   = 1500
whisper_model_load: n_audio_state = 384
whisper_model_load: n_audio_head  = 6
whisper_model_load: n_audio_layer = 4
whisper_model_load: n_text_ctx    = 448
whisper_model_load: n_text_state  = 384
whisper_model_load: n_text_head   = 6
whisper_model_load: n_text_layer  = 4
whisper_model_load: n_mels        = 80
whisper_model_load: ftype         = 7
whisper_model_load: qntvr         = 2
whisper_model_load: type          = 1 (tiny)
whisper_model_load: adding 1607 extra tokens
whisper_model_load: n_langs       = 99
whisper_model_load:          CPU total size =    42.96 MB
whisper_model_load: model size    =   42.96 MB
whisper_backend_init_gpu: no GPU found
whisper_init_state: kv self size  =    3.15 MB
whisper_init_state: kv cross size =    9.44 MB
whisper_init_state: kv pad  size  =    2.36 MB
whisper_init_state: compute buffer (conv)   =   13.21 MB
whisper_init_state: compute buffer (encode) =   64.81 MB
whisper_init_state: compute buffer (cross)  =    3.89 MB
whisper_init_state: compute buffer (decode) =   95.91 MB
audio_ctx 0: 53.4 s:  And so my fellow Americans ask not what your country can do for you  ask what you can do for your country.
whisper_backend_init_gpu: no GPU found
whisper_init_state: kv self size  =    3.15 MB
whisper_init_state: kv cross size =    9.44 MB
whisper_init_state: kv pad  size  =    2.36 MB
whisper_init_state: compute buffer (conv)   =   13.21 MB
whisper_init_state: compute buffer (encode) =   64.81 MB
whisper_init_state: compute buffer (cross)  =    3.89 MB
whisper_init_state: compute buffer (decode) =   95.91 MB
audio_ctx 678: 57.8 s:  And so my fellow Americans ask not what your country can do for you  ask what you can do for your country.
whisper_init_from_file_with_params_no_state: loading model from '/no/such/model.bin'
whisper_init_from_file_with_params_no_state: failed to open '/no/such/model.bin'
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 111.38s

exit 0
```
