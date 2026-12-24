//! Prepares the Tauri build and names the commands, so that each one needs a permission.

fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "app_info",
        "apps_details",
        "apps_show_folder",
        "job_cancel",
        "job_start",
        "plan_create",
        "plan_measure",
        "settings_get",
        "settings_set",
        "system_access",
        "system_open",
    ]);
    if let Err(error) =
        tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
    {
        println!("cargo::error={error:#}");
    }
}
