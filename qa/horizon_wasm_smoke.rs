//! Sandbox smoke test for the compiled third-party package.
#[path = "../src/test_stack.rs"]
mod test_stack;

use horizon_mod_package::Package;
use horizon_mod_wasm::{WasmPackage, load};
use mod_api::prelude::{ConfigClientHost, ConfigHost};
use mod_api::{PackageInfo, PackageKind, Side, Text, ToastKind};

#[derive(Default)]
struct Client {
    disabled: bool,
    override_key: Option<(&'static str, bool)>,
    all_off: bool,
}
impl mod_api::Host for Client {}
mod_api::impl_host_areas!(Client, except(config));
impl ConfigHost for Client {
    fn on(&self, id: &str) -> bool {
        id == "toastcontrol" && !self.disabled
    }
}
impl mod_api::ClientHost for Client {}
mod_api::impl_client_host_areas!(Client, except(config));
impl ConfigClientHost for Client {
    fn setting_bool(&self, key: &str) -> Option<bool> {
        self.override_key
            .and_then(|(k, value)| (key == k).then_some(value))
            .or_else(|| self.all_off.then_some(false))
    }
}

#[test]
fn compiled_toast_control_runs_through_the_unmodified_wasm_dispatch() {
    test_stack::on_guest_stack(|| {
        mod_api::__private::initialize().unwrap();
        let std = std::fs::read(std::env::var_os("TOAST_CONTROL_WASM_STD").unwrap()).unwrap();
        let old_path = std::env::var_os("TOAST_CONTROL_OLD_HMOD").unwrap();
        let old_path = std::path::Path::new(&old_path);
        let old = load(
            &std,
            vec![WasmPackage {
                manifest: Package::read(old_path).unwrap().manifest,
                module: Package::read_wasm(old_path).unwrap(),
            }],
        );
        assert_eq!(old.manifests().len(), 0);
        assert_eq!(old.refused.len(), 1);
        assert_eq!(old.refused[0].0, "toastcontrol");
        let reason = old.refused[0].1.to_string();
        assert!(
            matches!(
                &old.refused[0].1,
                horizon_mod_wasm::Refusal::Denied { call }
                    if call == "ClientHost::clipboard_text" || call == "ClientHost::set_clipboard_text"
            ),
            "old package was refused for an unexpected reason: {reason}"
        );
        println!("Published 0.1.0 refused as expected: {reason}");
        let path = std::env::var_os("TOAST_CONTROL_HMOD").unwrap();
        let path = std::path::Path::new(&path);
        let manifest = Package::read(path).unwrap().manifest;
        let info = PackageInfo::new(
            manifest.id.clone(),
            manifest.version.clone(),
            PackageKind::Code,
            Side::Client,
            vec![manifest.id.clone()],
            vec![],
        );
        let loaded = load(
            &std,
            vec![WasmPackage {
                manifest,
                module: Package::read_wasm(path).unwrap(),
            }],
        );
        assert!(loaded.refused.is_empty(), "{:?}", loaded.refused);
        assert_eq!(loaded.manifests().len(), 1);
        loaded.initialize(&[info]).unwrap();
        mod_api::testing::with_mods(loaded.into_mods().into(), || {
            mod_api::__private::install_parts(
                mod_api::__private::mods(),
                &mod_api::__private::part_tests::rule_schema(),
                |_| false,
            )
            .unwrap();
            for key in [
                "block_all",
                "block_standard",
                "block_advancements",
                "block_recipes",
                "block_tutorial",
                "block_system",
                "block_other",
            ] {
                assert!(
                    mod_api::__private::setting("toastcontrol", key).is_some(),
                    "missing {key}"
                );
            }
            mod_api::__private::mark_game_thread();
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let fire = |host: &Client, kind| {
                let mut title = Text::literal("unchanged title");
                let mut body = Some(Text::literal("unchanged body"));
                let mut cancelled = false;
                mod_api::dispatch_toast_add(host, kind, &mut title, &mut body, &mut cancelled);
                assert_eq!(title, Text::literal("unchanged title"));
                assert_eq!(body, Some(Text::literal("unchanged body")));
                cancelled
            };
            let kinds = [
                ToastKind::Advancement,
                ToastKind::Recipe,
                ToastKind::Tutorial,
                ToastKind::System,
                ToastKind::Other,
                ToastKind::Mod,
            ];
            assert_eq!(
                kinds.map(|kind| fire(&Client::default(), kind)),
                [true, true, true, false, false, false]
            );
            // Every default-on category can be restored individually.
            for (key, kind) in [
                ("block_advancements", ToastKind::Advancement),
                ("block_recipes", ToastKind::Recipe),
                ("block_tutorial", ToastKind::Tutorial),
            ] {
                let client = Client {
                    override_key: Some((key, false)),
                    ..Client::default()
                };
                assert!(!fire(&client, kind), "{key} did not restore its toast");
            }

            // Each explicit switch is tested with every other setting off.
            for (key, expected) in [
                (
                    "block_advancements",
                    [true, false, false, false, false, false],
                ),
                ("block_recipes", [false, true, false, false, false, false]),
                ("block_tutorial", [false, false, true, false, false, false]),
                ("block_system", [false, false, false, true, false, false]),
                ("block_other", [false, false, false, false, true, true]),
                ("block_standard", [true, true, true, true, false, false]),
                ("block_all", [true; 6]),
            ] {
                let client = Client {
                    override_key: Some((key, true)),
                    all_off: true,
                    ..Client::default()
                };
                assert_eq!(kinds.map(|kind| fire(&client, kind)), expected, "{key}");
            }
            let client = Client {
                all_off: true,
                ..Client::default()
            };
            assert_eq!(kinds.map(|kind| fire(&client, kind)), [false; 6]);
            let client = Client {
                disabled: true,
                override_key: Some(("block_all", true)),
                ..Client::default()
            };
            assert_eq!(kinds.map(|kind| fire(&client, kind)), [false; 6]);
        });
    });
}
