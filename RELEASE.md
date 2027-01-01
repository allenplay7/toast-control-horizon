# Toast Control 0.1.1 for Horizon

Filter advancement, recipe, tutorial, system, and now-playing notifications
from **Mods > Toast Control > Config**. Advancement, recipe, and tutorial
popups are hidden by default. Progress and recipe unlocks are unaffected.

This rebuild addresses the obsolete SDK clipboard import rejection
reported in https://github.com/horizon-rust/horizon-mods/issues/4402.
The existing music/other category includes notifications added by mods.

- Format: client-side WebAssembly `.hmod`
- Project ID: `toastcontrol`
- Game target: Horizon 26.4.1, Nightly 2026-12-31
- Build reference: `b7fad5b4222906033b3a3621924169e9256b1eee`
- License: MIT
- Scope: filtering only. No game patch, client rebuild, or server installation.

## Horizon mod API limitations

Horizon lets this mod filter new toasts by category before they enter the
queue. The public API doesn't expose queue clearing, position, stacking,
appearance, animation, or duration. That's why the standalone release
doesn't carry the Java mod's visual controls, class-name filters, or
clear-all shortcut.

Original mod by Shadows-of-Fire (Brennan Ward).
https://github.com/Shadows-of-Fire/Toast-Control
