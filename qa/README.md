# Headless runtime verification

`bash tools/build-nightly.sh` builds and checks 0.1.1, then compiles this
test against the exact target Horizon checkout. It uses the unmodified
production WASM loader and generated toast dispatcher, not a mock WASM
interpreter.

The fixture first verifies that the genuine, registry-hashed 0.1.0 package is
refused by the latest runtime, then verifies that the rebuilt package loads.
It checks six toast kinds, each explicit setting, defaults,
disabled mod behaviour and unchanged title/description. The script
generates the target game's shared WebAssembly standard library using the
same pinned tool as the game. It does not require Minecraft resources.

This is headless admission-hook evidence, not a rendered or interactive
game test; it cannot alone verify config persistence, toast visual
behaviour or actual recipe and advancement progress.
