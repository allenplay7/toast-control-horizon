# Toast Control registry submission draft

The temporary mirror hosts existing downloads only. This draft is for a
pull request to the official Horizon mod registry when it accepts submissions.

1. Publish the port source under MIT in a public GitHub repository that you control.
2. Attach the verified `toastcontrol-0.1.0.hmod` to a release in that repository.
3. Set `repo`, `owners`, `owner_ids` and the actual release date in
   `mods/toastcontrol.toml`. Set `authors` if you want it displayed.
4. Add the TOML and `icons/toastcontrol.png` to the registry pull request.
   Put the direct GitHub release asset link in the draft PR description below.

[Horizon publishing instructions](https://playhorizon.dev/docs/publish-a-mod)

## Draft pull request description

Add Toast Control 0.1.0, a client-only WebAssembly port of Shadows-of-Fire's
Toast Control. It filters notifications through Horizon's public toast hook,
without game patches, mixins, or a server mod.

Package check passed. A headless test loaded the package through Horizon's
unmodified WebAssembly loader and verified filter defaults, setting overrides,
and disabling the mod. No in-game test was performed.

Source: https://github.com/allenplay7/toast-control-horizon

Release asset: https://github.com/allenplay7/toast-control-horizon/releases/download/v0.1.0/toastcontrol-0.1.0.hmod
