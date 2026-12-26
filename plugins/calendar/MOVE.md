# From the core into the app

What the core proved about calendars, and what proves it here. App tests run with `acloud-plugin test` against a real PostgreSQL. "Trial server" means a server without any calendar of its own, with this app installed, asked over HTTP with an app password.

State: `green` is proven here. `platform` is proven by the platform, because the app no longer decides it. `left out` has a reason beside it.

## CalDAV

| Core test | App test | State |
| --- | --- | --- |
| **caldav** `well_known_urls_redirect_to_the_dav_root` | trial server: 301 to `/remote.php/dav/`. The path stands in `plugin.toml` | green |
| `a_client_can_discover_homes_and_the_default_collections` | `dav::calendars::a_client_finds_the_first_calendar`, `dav::client::a_phone_finds_its_calendars_and_makes_one`; the principal: trial server | green |
| `objects_are_stored_served_listed_and_guarded_by_etags` | `dav::objects::objects_are_stored_and_served_as_they_were_sent`, `objects_are_listed_and_guarded_by_etags`, `the_largest_event_comes_back_as_it_was_sent` | green |
| `bad_objects_and_clashing_uids_are_refused` | `dav::objects::bad_objects_and_clashing_uids_are_refused` | green |
| `calendars_can_be_created_changed_and_removed` | `dav::calendars::calendars_can_be_created_changed_and_removed` | green |
| `the_ctag_and_sync_token_move_with_every_change` | `dav::calendars::the_ctag_moves_with_every_change`, `dav::objects::a_refused_write_leaves_the_sync_token_alone` | green |
| **caldav_reports** `calendar_queries_find_events_in_a_range_including_recurrences` | `dav::reports`, same name | green |
| `multiget_returns_what_exists_and_404_for_the_rest` | `dav::reports`, same name | green |
| `sync_collection_reports_changes_and_deletions_since_a_token` | `dav::reports`, same name, `a_name_deleted_and_written_again_is_told_once_as_changed`, `two_writers_and_a_reader_in_between_lose_no_change` | green |
| `address_books_store_search_and_sync_cards` | belongs to the contacts app | left out |
| `other_users_cannot_reach_a_calendar_or_address_book` | `dav::objects::nobody_reaches_the_calendar_of_someone_else` | green |
| `a_hostile_recurrence_rule_costs_little` | `dav::reports::a_hostile_recurrence_rule_costs_little`, `hostile_xml_is_refused` | green |
| `objects_can_be_copied_and_moved_between_the_calendars_of_one_person` | `dav::objects::objects_are_copied_and_moved_between_own_calendars` | green |
| **caldav_scheduling** `saving_an_event_with_guests_schedules_and_answers_flow_back` | `dav::scheduling::an_invitation_reaches_people_and_says_who_was_not_told`, `an_answer_reaches_the_organizer_and_nothing_loops`, `changes_and_the_end_of_a_meeting_reach_the_guests`, `a_phone_finds_its_inbox` | green |
| `forged_organisers_send_nothing_and_the_outbox_only_answers_free_busy` | `dav::scheduling::nobody_invites_or_answers_in_the_name_of_others`, `the_outbox_answers_only_when_somebody_is_free`, `dav::sharing::a_calendar_shared_as_busy_only_does_not_exist_for_phones` | green |
| `people_named_by_the_server_are_invited_and_phones_read_the_answer` | `dav::scheduling::guests_chosen_by_name_are_invited_and_answer` | green |
| **caldav_sharing** `a_shared_calendar_shows_up_for_the_sharee_with_the_right_privileges` | `dav::sharing::a_reader_finds_the_shared_calendar_and_only_what_is_shown`, `a_reader_writes_nothing_and_an_editor_writes_into_the_owners_calendar`, `whoever_leaves_a_calendar_takes_nothing_with_them` | green |

## Collections

| Core test | App test | State |
| --- | --- | --- |
| **collections** `everybody_gets_one_default_calendar_and_address_book` | `provider::everybody_has_a_calendar_from_the_start`, `dav::calendars::a_client_finds_the_first_calendar` | green |
| `collections_can_be_created_changed_and_deleted_but_the_default_stays` | `provider::a_calendar_is_made_named_anew_and_deleted_with_its_events`, `dav::calendars::calendars_can_be_created_changed_and_removed` | green |
| `the_number_of_collections_is_limited` | `dav::calendars::a_person_has_at_most_a_hundred_calendars` | green |
| `objects_follow_etags_conditions_and_unique_uids` | `dav::objects::objects_are_listed_and_guarded_by_etags`, `bad_objects_and_clashing_uids_are_refused` | green |
| `other_people_cannot_see_or_touch_anything` | `dav::objects::nobody_reaches_the_calendar_of_someone_else`, `people::nobody_reaches_the_calendar_of_somebody_else` | green |
| **collections_queries** `sync_tokens_report_changes_and_deletions` | `dav::reports::sync_collection_reports_changes_and_deletions_since_a_token` | green |
| `time_range_queries_use_the_index_and_expand_recurrences` | `dav::reports::calendar_queries_find_events_in_a_range_including_recurrences`, `provider::only_events_that_touch_the_span_are_read` | green; times are measured with all apps after the release |
| `a_hostile_recurrence_rule_is_stored_cheaply_and_never_expanded_without_limit` | `dav::reports::a_hostile_recurrence_rule_costs_little` | green |
| `address_books_store_cards_and_search_them` | belongs to the contacts app | left out |
| `deleting_a_user_removes_the_calendar_data` | `keeping::nothing_stays_of_a_person_who_was_removed` | green |
| **collections_changes** `old_changes_are_pruned_and_tokens_older_than_that_are_refused` | `keeping::old_deletions_are_forgotten_and_older_tokens_refused` | green |
| `a_collection_keeps_only_its_latest_changes` | `keeping::only_the_latest_changes_are_remembered`. Only deletions are kept as a log, the events carry their own number: a token stays good until a deletion it would need is forgotten | green |
| `objects_move_and_copy_between_calendars_of_one_person` | `dav::objects::objects_are_copied_and_moved_between_own_calendars`, `provider::an_event_moves_only_into_a_calendar_one_may_change` | green |
| **collections_migration** `contacts_from_before_get_their_whole_name_and_their_groups` | belongs to the contacts app, and no old data is taken over | left out |

## Sharing

| Core test | App test | State |
| --- | --- | --- |
| **calendar_sharing** `a_viewer_sees_open_events_a_block_for_confidential_ones_and_no_private_ones` | `dav::sharing::a_reader_finds_the_shared_calendar_and_only_what_is_shown` | green |
| `a_masked_event_keeps_its_time_and_nothing_else` | the same test | green |
| `busy_only_shows_nothing_but_busy_blocks` | `people::whoever_sees_only_free_and_busy_learns_no_titles`, `dav::sharing::a_calendar_shared_as_busy_only_does_not_exist_for_phones` | green |
| `an_editor_may_write_but_not_manage_and_access_ends_with_the_share` | `people::a_shared_calendar_is_changed_only_with_the_right_and_only_while_shared`, `dav::sharing::only_the_owner_gives_the_right_to_manage` | green |
| **calendar_sharing_groups** `groups_roles_leaving_and_removed_people_are_handled` | `dav::sharing::a_group_opens_a_calendar_and_the_better_right_counts`, `only_the_owner_gives_the_right_to_manage`, `whoever_leaves_a_calendar_takes_nothing_with_them`. That a share ends with its group or person is decided by the platform | green, platform |
| `address_books_share_without_a_busy_role` | belongs to the contacts app | left out |

Whoever may edit a shared calendar can neither overwrite nor delete a private event of the owner (404) or a confidential one (403), also when they guess its name: `dav::sharing::a_reader_writes_nothing_and_an_editor_writes_into_the_owners_calendar`.

The core test `iam/collections::a_rule_can_take_writing_away_from_a_calendar_editor_and_the_explainer_says_so` belongs to the platform: rules act on the rights this app asks for on each request.

## Invitations

| Core test | App test | State |
| --- | --- | --- |
| **calendar_invites** `an_invitation_reaches_people_of_the_installation_and_says_who_was_not_notified` | `dav::scheduling::an_invitation_reaches_people_and_says_who_was_not_told` | green |
| `answering_is_written_to_the_organisers_event_and_nothing_loops` | `dav::scheduling::an_answer_reaches_the_organizer_and_nothing_loops`, `whoever_deletes_the_invitation_declines_it` | green |
| `changes_and_cancellations_reach_participants_and_a_participant_may_only_answer` | `dav::scheduling::changes_and_the_end_of_a_meeting_reach_the_guests`, `a_guest_invites_nobody` | green |
| **calendar_invites_more** `removing_a_guest_cancels_the_event_in_their_calendar` | `dav::scheduling::a_guest_taken_off_the_list_sees_the_series_cancelled` | green |
| `forged_organisers_and_forged_answers_do_nothing` | `dav::scheduling::nobody_invites_or_answers_in_the_name_of_others` | green |
| `free_busy_follows_the_sharing_role_and_skips_free_declined_and_cancelled_events` | `dav::scheduling::the_outbox_answers_only_when_somebody_is_free`, `provider::the_free_times_of_somebody_tell_when_and_not_what` | green |
| **calendar_invites_names** `a_guest_chosen_by_user_name_is_invited_and_answers` | `dav::scheduling::guests_chosen_by_name_are_invited_and_answer` | green |
| `an_organizer_without_an_address_invites_and_unknown_names_are_reported` | the same test | green |

Guests with an address elsewhere get a mail when the meeting is written on the page. When a phone writes it, they get the same mail, and an answer given on a phone reaches an organizer elsewhere: `dav::outside`. Nobody gets a mail for a meeting that is over. They are marked as "on the way" (`SCHEDULE-STATUS=1.0`), and as not told only when the organizer has no mailbox here.

## Reminders

| Core test | App test | State |
| --- | --- | --- |
| **alarms** `a_due_alarm_reaches_the_handler_once` | `alarms::an_alarm_rings_once_and_only_for_the_owner` | green |
| `only_people_who_may_change_the_calendar_are_reminded_and_private_stays_private` | only the owner is reminded: a job cannot ask who else may change a calendar | waits for the platform |
| `a_waiting_alarm_is_dropped_for_whoever_lost_the_right_or_came_too_late` | nothing waits, an alarm is told in the same step: `alarms::what_was_moved_cancelled_or_deleted_stays_silent` | green |
| `an_alarm_missed_for_more_than_an_hour_is_never_raised` | `alarms::an_alarm_missed_for_more_than_an_hour_stays_silent` | green |

New here: a cancelled meeting no longer rings.

## Turned round on purpose

The core let phones in with the password of the account. Here the password of the account is refused with 401 and only an app password opens the calendars. The account password with a second factor must not open a side door that never asks for the second factor. The trial server proves both halves.

## Waits for the platform

| What | Smallest code that should work |
| --- | --- |
| Reminding everybody who may change a calendar | in a job: `calendar.resource().people("edit")?` |
| The address of a person without a confirmed email, on the principal | `href = ["mailto:{email}", "principal:principals/users/{account}"]` in `[[dav.principal]]` |
| `POST` in the `Allow` header of the outbox | nothing to write, the platform answers `OPTIONS` |
| `duplicated_attributes = "allow"` in `Cargo.toml` | goes away once the table attribute of the SDK writes the permission into its own code |
