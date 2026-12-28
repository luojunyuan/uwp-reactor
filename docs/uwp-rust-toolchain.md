# UWP Rust Toolchain

The project pins `nightly-2026-12-18`, the last `1.102.0-nightly` ([781473635](https://github.com/rust-lang/rust/commit/78147363537551730187a46a130ed2bc2b08a8bd)).

`build-std` compiles `std` and `panic_abort` from source for the UWP target. It requires nightly Cargo, nightly rustc, and `rust-src`. Beta cannot use `-Z build-std`. The `panic = "abort"` setting itself works on stable and beta.

| Date (UTC) | File and commit | Purpose |
| --- | --- | --- |
| 2026-11-30 | [x86_64_uwp_windows_msvc.rs](https://github.com/rust-lang/rust/blob/2477b2948a612527af1944b052a68dc995301720/compiler/rustc_target/src/spec/targets/x86_64_uwp_windows_msvc.rs) · [2477b2948a61](https://github.com/rust-lang/rust/commit/2477b2948a612527af1944b052a68dc995301720) | Add `standard_library_support` metadata for x64 UWP. |
| 2026-03-22 | [windows_uwp_msvc.rs](https://github.com/rust-lang/rust/blob/40ebcc031da647d6a76deaf05c471b7a1d4aa228/compiler/rustc_target/src/spec/base/windows_uwp_msvc.rs) · [40ebcc031da6](https://github.com/rust-lang/rust/commit/40ebcc031da647d6a76deaf05c471b7a1d4aa228) | Rename `abi` to `cfg_abi` and `Abi` to `CfgAbi`. |
