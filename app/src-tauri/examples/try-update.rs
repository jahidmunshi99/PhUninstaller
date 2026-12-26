//! Only for the CI, never part of the app: updates an installed PhUninstaller from a server on this
//! machine and with a key that is thrown away, through the same code as the app.
//!
//! `try-update <address of latest.json> <public key> <installed program>`
#![allow(clippy::panic, reason = "a test stops at the first surprise")]

use phu_core::error::EngineError;
use phu_core::jobs::JobContext;
use phuninstaller_lib::own_update;
use serde_json::json;
use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::UpdaterExt;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [address, key, program] = &arguments[..] else {
        panic!("three arguments are needed");
    };
    let mut context = mock_context(noop_assets());
    let settings = json!({
        "pubkey": key,
        "endpoints": [address],
        "requireSignedVersion": true,
        // The server on this machine has no certificate.
        "dangerousInsecureTransportProtocol": true,
    });
    let plugins = &mut context.config_mut().plugins.0;
    plugins.insert("updater".into(), settings);
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap_or_else(|error| panic!("{error}"));

    let updater = app.updater_builder().executable_path(program);
    let job = JobContext::here(|event| println!("{event:?}"));
    // On Windows the program ends inside.
    match own_update::install(updater, || Ok::<_, EngineError>(()), &job) {
        Ok(is_installed) => println!("installed: {is_installed}"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
