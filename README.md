# Toast Control for Horizon

Choose which Minecraft toast notifications appear in Horizon. This is a
client-only WebAssembly mod. It uses Horizon's public toast hook and does not
patch or rebuild the game, change advancement or recipe progress, or require a
server-side install.

## Install

1. Close the game. Remove the old Toast Control 0.1.0 package (if installed),
   then copy `toastcontrol-0.1.1.hmod` into `horizon-mods/` within the
   game directory that contains `options.txt`.
2. In the game directory's `horizon-mods.txt`, add or update the line
   `mod.toastcontrol:true`.
3. Start Horizon. Open **Mods > Toast Control > Config** to change the filters.

The mod hides advancement, recipe and tutorial popups by default. System, music and other mods'
popups remain on. You can change each filter group independently or block
all toasts or all four standard categories. System notices include resource-pack
and backup messages. The music and other toasts filter also hides notifications added by
mods; it does not stop music or hide the pause menu's song label.

## Horizon mod API limitations

This port uses Horizon's public `toast_add` hook. It can identify a toast by
its category and cancel it before it enters the queue. It cannot clear toasts
that are already queued or visible. The public hook also doesn't expose toast
position, stacking or slot count, backgrounds or opacity, animation, or
display duration. In-place updates to existing recipe and system toasts
don't fire a new add event.

The Java mod's class-name filter and clear-all hotkey aren't available in this
edition. Horizon exposes toast categories rather than Java classes, and
provides no public way to clear the queue. The stock client handles all
rendering and timing for toasts that aren't blocked.

[Horizon toast hook reference](https://github.com/horizon-rust/horizon/blob/b7fad5b4222906033b3a3621924169e9256b1eee/docs/modding/src/how-to/client/toast-notifications.md)

## Compatibility and build

Target: Horizon 26.4.1, Nightly 2026-12-31
[`b7fad5b4222906033b3a3621924169e9256b1eee`](https://github.com/horizon-rust/horizon/tree/b7fad5b4222906033b3a3621924169e9256b1eee)
and its pinned Rust 1.99.1 toolchain. Version 0.1.0's WASM was rejected by
newer builds because it imported the now-blocked clipboard API; 0.1.1 is
a rebuild against the current SDK, not a native patch. Other Nightlies
need a compatible WebAssembly API and may require a new build.

Run `bash tools/build-nightly.sh` from this repository with Rustup and
Git installed. It stages only the actual mod files, installs the exact
Horizon build tool, verifies the package with the official checker and
exercises the package through the matching runtime. The staged files and
generated package do not overwrite installed games or saves.

The repository root `SHA256SUMS` records the historical 0.1.0 files only;
0.1.1 build and release checksums are generated from the new package.

Based on [Toast Control](https://github.com/Shadows-of-Fire/Toast-Control)
by Shadows-of-Fire (Brennan Ward). Licensed under MIT.
