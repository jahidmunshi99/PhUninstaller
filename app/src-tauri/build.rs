//! Prepares the Tauri build and names the commands, so that each one needs a permission.

fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "app_info",
        "apps_details",
        "apps_show_folder",
        "history_list",
        "history_restore",
        "job_cancel",
        "job_start",
        "own_update",
        "own_update_install",
        "own_update_open",
        "plan_choose",
        "plan_create",
        "plan_execute",
        "plan_measure",
        "quarantine_purge",
        "settings_get",
        "settings_set",
        "startup_set",
        "system_access",
        "system_open",
        "update_open",
    ]);
    if let Err(error) =
        tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
    {
        println!("cargo::error={error:#}");
    }
}
