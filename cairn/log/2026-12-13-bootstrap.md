---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free-hosts' fs module (io-free-hosts 94a82b2, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`, `io-<id>-std` being the blocking one and the base of the others. This is the filesystem domain's std host, answering io-fs.

The host, its held files and its exact paths came over unchanged in behaviour. What changed is the shape around them:

- paths: `io_free_hosts::fs::std` became the crate root, `io_fs_std`, exporting `Module<'a>`, `Slot`, `FsHostStd`, `fs_path_from_std` and `fs_path_to_std`; the requests are io-fs's (`io_fs::*` for `io_free::fs::*`);
- `Slot` names io-fs's `FsSlot`, where it named `io_free::slot::Fs`;
- no cargo feature: the `fs` and `std` features of io-free-hosts are the crate itself, same-file still pulled outside Unix alone;
- rust-version 1.88, for the let chains the host already used.

io-free-hosts' tests came over: tests/fs.rs (24 tests) and the two unit tests of the module (a link renamed after the listing, WTF-8 round trips).

Capabilities recorded: fs.
