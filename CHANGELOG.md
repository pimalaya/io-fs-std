# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the blocking std host of the io-fs requests, carved out of io-free-hosts' `fs` module: `FsHostStd` (`new`, `hold`, `release`), serving the `Fs` group with `std::fs` and holding open the files an application locks, with `fs_path_from_std` and `fs_path_to_std` converting a std `Path` to io-fs's `FsPath` and back exactly.

  Paths `io_free_hosts::fs::std` become `io_fs_std`: the crate root exports `Module<'a>` and `Slot` (`io_fs::FsSlot`), so a catalogue reads `fs: io_fs_std;`. The crate has no cargo feature.
