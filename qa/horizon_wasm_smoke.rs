//! Sandbox smoke test for the compiled third-party package.
#[path = "support/no_hooks.rs"]
mod no_hooks;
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
    }
}

#[test]
fn compiled_toast_control_runs_through_the_unmodified_wasm_dispatch() {
    test_stack::on_guest_stack(|| {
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
            &std::fs::read(std::env::var_os("TOAST_CONTROL_WASM_STD").unwrap()).unwrap(),
            vec![WasmPackage {
                manifest,
                module: Package::read_wasm(path).unwrap(),
            }],
        );
        assert!(loaded.refused.is_empty(), "{:?}", loaded.refused);
        loaded.initialize(&[info]).unwrap();
        mod_api::testing::with_mods(loaded.mods.into(), || {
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
            ];
            assert_eq!(
                kinds.map(|kind| fire(&Client::default(), kind)),
                [true, true, true, false, false]
            );
            let client = Client {
                disabled: false,
                override_key: Some(("block_recipes", false)),
            };
            assert!(!fire(&client, ToastKind::Recipe));
            let client = Client {
                disabled: false,
                override_key: Some(("block_all", true)),
            };
            assert_eq!(kinds.map(|kind| fire(&client, kind)), [true; 5]);
            let client = Client {
                disabled: true,
                override_key: Some(("block_all", true)),
            };
            assert_eq!(kinds.map(|kind| fire(&client, kind)), [false; 5]);
        });
    });
}
