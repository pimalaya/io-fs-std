---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings 1 to 9 of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/ with no network, a coroutine driven by hand; integration tests in tests/ running production code through the public interface against real implementations, the OS with a temporary directory included. This proposal is the inventory, revised after the rulings; it changes no code.

io-fs-std is a host: what it does is `std::fs`. Its tests/fs.rs runs every request through the fs module of a real catalogue (`app! { fs: io_fs_std; }`, the public interface) against a temporary directory. The `Host` wrapper there (lines 30-111) only calls the real catalogue, one request per call: it is not a fake, and under ruling 2 those tests are integration on the OS (the old "L (host)" rows, Q1 of the earlier draft, now answered). io-maildir, io-mbox and io-vdir lean on the same reading for their on-disk tests. What is a decision of the host (which held file a path reaches, what a rename does to the held table, which error kind an `io::Error` becomes) is extracted and unit tested (P, U).

## Counts

Pure unit tests in src/: 1 (src/lib.rs `mod wtf8`, utf16_units_round_trip_through_wtf8), counted only.

Classified: 26 tests, 1 in src/lib.rs and 25 in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 2 | fs.rs 1, readme.rs 1 |
| H, hand driver in tests/ | 0 | |
| F, fake module | 0 | |
| C, coroutine by hand needed | 0 | |
| O, orchestration | 0 | a library |
| P, policy | 5 | fs.rs 5 |
| G, global instrument | 0 | |
| I, integration (OS, tempdir) | 18 | fs.rs 18 |
| K, keep otherwise | 1 | src/lib.rs 1 |

Per test binary today (test attributes counted, no build): lib 2 (one unix only), fs 24, readme 1. After the change: lib 9 (2 + 5 P + fs_error + the readme check, Q3), fs 18, readme gone; 19 if Q4 keeps the 5 P scenarios on the tempdir as well.

## Tables

### src/lib.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| a_link_renamed_after_the_listing_is_no_link | K | A link renamed between `read_dir` and the kind read: the race needs a real directory and the private `entry_kind`; the public interface cannot interleave it. A unit test of a file's item that touches a tempdir, no network, so tests-002 admits it in src/. | stays; Q2 |

### tests/fs.rs (FsHostStd through a catalogue, in a tempdir)

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| a_file_is_written_whole_as_its_mode_says | I | OS tempdir: `CreateNew`, `Create`, `Append` on a real file. | keep |
| a_private_file_is_its_owner_alone | I | OS tempdir: the mode the OS gives a private file (unix). | keep |
| a_range_is_read_and_written_at_its_offset | I | OS tempdir: positioned I/O. | keep |
| a_directory_lists_its_entries_with_their_kind | I | OS tempdir: real `read_dir` and kinds. | keep |
| a_directory_is_removed_empty_or_whole | I | OS tempdir: `remove_dir` and `remove_dir_all`. | keep |
| a_path_is_renamed_copied_removed_and_described | I | OS tempdir: rename, copy, remove, meta. | keep |
| a_path_refused_is_permission_denied | I | OS tempdir: the errno the OS gives a refused path (unix). | keep |
| a_failure_keeps_the_io_error_whole | U | An unmapped kind kept whole as the source. | `fs_error`, with a built `io::Error` |
| a_held_file_answers_every_request_on_its_path | I | OS tempdir: every request through the held descriptor after a rename behind the host. | keep |
| a_held_file_follows_its_rename_and_goes_with_its_removal | P | The held table after a rename and a removal by the host. | extract from `path_rename` and `file_remove`: `fn fs_held_renamed(held: &mut Vec<FsHeld>, moved: Option<usize>, replaced: Option<usize>, to: &str)` |
| a_held_file_answers_every_spelling_of_its_path | P | A path not named but leading to the held file reaches it (unix). | extract from `held_position` (lines 422-441): `fn fs_held_position(held: &[FsHeld], path: &OsStr, id: Option<&FsId>) -> Result<Option<usize>, FsError>` |
| a_failed_removal_keeps_the_file_held | I | OS tempdir: a removal the OS refuses leaves the table as it was (unix). | keep |
| a_failed_recursive_removal_keeps_the_file_held | I | OS tempdir: same for `remove_dir_all` (unix). | keep |
| a_rename_onto_itself_keeps_the_file_held | P | `moved` equal to `replaced` forgets nothing. | `fs_held_renamed` |
| a_held_file_removed_outside_leaves_its_path_stale | P | Named but not the same file: `Replaced`. | `fs_held_position` |
| a_held_path_replaced_behind_the_host_reaches_no_other_file | P | Same decision, another file at the path. | `fs_held_position` |
| a_held_file_follows_its_parent_renamed | I | OS tempdir: identity through a renamed parent directory. | keep |
| a_held_file_goes_with_its_parent_removed_by_another_spelling | I | OS tempdir: `held_inside` walking the real tree. | keep |
| a_file_as_parent_is_not_found | I | OS tempdir: the OS answers `ENOTDIR`, mapped to `NotFound`. | keep |
| a_file_copied_onto_itself_is_refused | I | OS tempdir: two paths to one file refused before the target is emptied. | keep |
| a_copy_onto_a_held_file_takes_the_source_permissions | I | OS tempdir: permissions through the held descriptor (unix). | keep |
| a_lossy_name_may_name_another_file | I | OS tempdir: a lossy listed name reaching another real file (linux). | keep |
| a_coroutine_is_answered_whole_by_the_host | I | OS tempdir: one coroutine asking several requests through the module. | keep |
| a_path_not_utf8_reaches_its_file_exactly | I | OS tempdir: a non-UTF-8 name reaching its file (unix). | keep |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module, or Q3 |

## Seams

Test-only code in production files:

| File | Lines | Count | What | Removal needs |
| --- | --- | --- | --- | --- |
| src/lib.rs | 802-865 | 64 | `wtf8_encode` and `wtf8_decode` under `#[cfg(any(windows, test))]`: Windows-only code compiled on Unix for the test alone, a `test` cfg on production items | Q5: compile them on Windows only and test them there (no Windows CI today, see gaps), or on every platform as plain items used by `fs_path_from_std` and `fs_path_to_std` on Windows (a `dead_code` question on Unix), or move them where `FsPath` lives (io-fs) as public conversions |

Layout, not a seam: src/lib.rs ends with two test modules, `#[cfg(all(test, unix))] mod tests` (lines 867-901) and `#[cfg(test)] mod wtf8` (903-931); crate-007 asks for one `mod tests` closing the file, the link race under its own `#[cfg(unix)]`.

Fakes in tests/: none. tests/fs.rs lines 24-158 (135 lines) are the real catalogue over `io_fs_std`, the `Host` wrapper calling it and parameter builders.

## Integration gaps

- Windows: the host carries Windows-only code (`fs_path_from_std`, `fs_path_to_std`, the WTF-8 spelling, `FsId` on Windows) and no test runs it on Windows: .github/workflows/tests.yml runs ubuntu-latest only. A `windows-latest` job running tests/fs.rs on its tempdir would cover it, and would let the WTF-8 test live under `#[cfg(windows)]` (Q5).
- macOS: same reasoning for the unix-but-not-linux paths (the held-file identity, permission modes); a `macos-latest` job would cover them. Lower value than Windows.

## Questions for the owner

- Q2: src/lib.rs a_link_renamed_after_the_listing_is_no_link touches a tempdir inside a unit test, the only way to reach `entry_kind` between the listing and the kind read. tests-002 bars only the network from unit tests, so this proposal keeps it as the one K; confirm, or drop it (the race io-maildir relies on would then be covered by no test).
- Q3: tests/readme.rs is neither a unit nor an integration test: move it to the test module of src/lib.rs, or make README.md the crate doc so its block is a doctest?
- Q4: the 5 P scenarios run today through the real host on a tempdir, which is integration under ruling 2. The pure decisions `fs_held_position` and `fs_held_renamed` get unit tests either way; do the tempdir tests go (this proposal's default, the decisions being the host's own code) or stay as I beside them (the OS's rename and inode answers are then covered too)? Linked: the extractions take `FsHeld`, which holds a `File`; a pure test needs an entry without a descriptor. Split `FsHeld` into the table entry (`FsId`, path) and the descriptors beside it, or test the decision over `(FsId, &str)` pairs?
- Q5: the `#[cfg(any(windows, test))]` seam on the WTF-8 functions, see Seams.
