# Toast Control 0.1.0 for Horizon

Filter advancement, recipe, tutorial, system, and now-playing notifications
from **Mods > Toast Control > Config**. Advancement, recipe, and tutorial
popups are hidden by default. Progress and recipe unlocks are unaffected.

- Format: client-side WebAssembly `.hmod`
- Project ID: `toastcontrol`
- Game: Horizon 26.3 with a compatible WebAssembly API
- Build reference: `1b5101404f39196c540433be43606a7811fc8105`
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
