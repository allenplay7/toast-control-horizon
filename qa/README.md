# Headless runtime verification

This test uses the unmodified Horizon wasm loader and generated toast
dispatcher. Copy `horizon_wasm_smoke.rs` to the pinned Horizon checkout as
`crates/horizon-mod-wasm/tests/toast_control_smoke.rs`.

After building this mod, generate the pinned game's shared WebAssembly standard
library with `cargo horizon-mod wasm-std /absolute/path/to/wasm-std.wasm`. From
the checked-out workspace, run:

```sh
TOAST_CONTROL_HMOD=/absolute/path/to/toastcontrol-0.1.0.hmod \
TOAST_CONTROL_WASM_STD=/absolute/path/to/wasm-std.wasm \
cargo test --locked -p horizon-mod-wasm --test toast_control_smoke
```

No Minecraft installation is needed for this test.
