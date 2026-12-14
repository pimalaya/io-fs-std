---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner rulings on Q2 (the link race K), Q3 (readme), Q4 (the P extractions and the `FsHeld` split) and Q5 (the WTF-8 `test` cfg): open.
- [ ] Extract `fs_held_position` and `fs_held_renamed` from `held_position`, `path_rename` and `file_remove`, behaviour unchanged, with `FsHeld` split as ruled in Q4, and unit test them with the 5 P scenarios; drop or keep the tempdir versions as ruled in Q4. Left as is until Q4 is ruled: the five tests stay in tests/fs.rs.
- [x] Unit test `fs_error` (an unmapped kind kept whole, the mapped kinds named), replacing tests/fs.rs a_failure_keeps_the_io_error_whole: same name, now in the test module closing src/lib.rs.
- [ ] Remove the `test` cfg from `wtf8_encode` and `wtf8_decode` as ruled in Q5, and move their test with them. Left as is.
- [x] Merge `mod tests` and `mod wtf8` of src/lib.rs into one closing `mod tests` (crate-007), the link race under `#[cfg(unix)]` and kept as it is until Q2 is ruled.
- [ ] tests/readme.rs as ruled in Q3. Left in place; its check now folds CRLF to LF, as io-notify-rust's does, so the Windows leg below reads the files git checks out there.
- [x] Keep the 18 I tests of tests/fs.rs (OS tempdir).
- [x] Integration gap: the check job of .github/workflows/tests.yml runs on `ubuntu-latest`, `macos-latest` and `windows-latest` (fmt, clippy, `cargo test --all-features`). Not run locally: the first macOS and Windows runs come with the push.
- [x] The `app!` of the src/lib.rs doc example imported rather than written inline (GUIDELINES crate-004).
- [x] Gate on Linux: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` default and all features, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 2, fs 24, readme 1) and after (lib 3, fs 23, readme 1). The one test gone from fs is the U row a_failure_keeps_the_io_error_whole, moved to lib under the same name.
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q2 to Q5 are ruled and carried out.
- [x] CI run 49382524808 (first macOS and Windows legs): a_held_file_follows_its_parent_renamed failed on Windows at its directory rename with `PermissionDenied` (Windows refuses to rename a directory holding an open file) and a_path_not_utf8_reaches_its_file_exactly failed on macOS at its own `fs::write` with `EILSEQ` (APFS refuses a name not UTF-8); both platform limits, not io-fs-std's: the first gated `not(windows)`, the second `all(unix, not(target_vendor = "apple"))`, each with the reason in its doc, and cairn/spec/fs.md says both.
