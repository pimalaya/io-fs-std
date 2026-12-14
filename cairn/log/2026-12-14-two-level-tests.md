---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) carried out, but for the rows waiting on the owner (Q2 the link race, Q3 the readme, Q4 the held-table decisions and the `FsHeld` split, Q5 the WTF-8 `test` cfg): the change stays active.

- a_failure_keeps_the_io_error_whole left tests/fs.rs for the test module closing src/lib.rs: a unit test of `fs_error` on built `io::Error`s, the mapped kinds named and any other kept whole as the source of `Failed`.
- src/lib.rs closes on one `mod tests` (crate-007), the link race under `#[cfg(unix)]`, the WTF-8 round trip and the `fs_error` test beside it.
- The check job runs on Ubuntu, macOS and Windows, so the Windows-only paths (`fs_path_from_std`, `fs_path_to_std`, the WTF-8 spelling) and the Unix-but-not-Linux ones are exercised by tests/fs.rs on a real tempdir. tests/readme.rs folds CRLF to LF for the Windows checkout.
- The `app!` of the src/lib.rs doc example is imported rather than written inline.

Counts per binary on Linux, default and all features alike: lib 2 to 3, fs 24 to 23 (the test moved to lib), readme 1 to 1.
