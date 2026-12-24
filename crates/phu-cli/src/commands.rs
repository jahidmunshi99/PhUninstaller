//! What `phu` can do.

use std::cell::RefCell;
use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use phu_core::features::apps::{AppRow, Apps};
use phu_core::model::app::{App, RunState, Scope, Signature};
use phu_core::model::size::Size;
use phu_core::platform::Platform;
use serde_json::json;

/// Lists installed apps. Nothing is changed or removed.
#[derive(Debug, Parser)]
#[command(name = "phu", version)]
pub struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List the installed apps
    List {
        /// Write JSON
        #[arg(long)]
        json: bool,
        /// Measure the size of every app, which takes a while
        #[arg(long)]
        sizes: bool,
    },
    /// Show everything about one app
    Info {
        /// The whole name of the app, or its id from `phu list --json`
        app: String,
        /// Write JSON
        #[arg(long)]
        json: bool,
    },
}

/// Runs a command.
///
/// # Errors
///
/// Only if the answer cannot be written.
pub fn run(
    arguments: Arguments,
    platform: Arc<dyn Platform>,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let apps = Apps::new(platform);
    let notes = RefCell::new(Vec::new());
    let mut hidden = 0;
    let found = apps.list(|row| {
        if matches!(row, AppRow::Place { .. } | AppRow::PlaceFailed { .. }) {
            notes.borrow_mut().push(row);
        }
    });
    let mut found = match found {
        Ok(found) => found,
        Err(error) => {
            writeln!(messages, "phu: the apps cannot be listed. {}", error.detail)?;
            return Ok(ExitCode::FAILURE);
        }
    };
    found.sort_by_key(|app| (app.name.to_lowercase(), app.id.clone()));
    for note in notes.into_inner() {
        match note {
            AppRow::Place {
                place,
                hidden: more,
                unreadable,
            } => {
                hidden += more;
                if unreadable > 0 {
                    writeln!(
                        messages,
                        "phu: {unreadable} entries not readable in {place:?}"
                    )?;
                }
            }
            AppRow::PlaceFailed { place } => {
                writeln!(
                    messages,
                    "phu: {place:?} could not be read, so apps are missing"
                )?;
            }
            _ => {}
        }
    }
    match arguments.command {
        Command::List { json, sizes } => {
            let size = |app: &App| apps.size(app, || false).unwrap_or(Size::Unknown);
            if json {
                let rows = found.iter().map(|app| {
                    let mut row = json!(app);
                    if sizes {
                        row["size"] = json!(size(app));
                    }
                    row
                });
                let answer = json!({ "apps": rows.collect::<Vec<_>>(), "hidden": hidden });
                writeln!(out, "{answer:#}")?;
            } else {
                for app in &found {
                    let version = app.version.as_deref().unwrap_or("-");
                    let scope = scope_text(app.scope);
                    write!(out, "{}  {version}  ({scope})", app.name)?;
                    if sizes {
                        write!(out, "  {}", size_text(size(app)))?;
                    }
                    writeln!(out)?;
                }
                writeln!(out, "{} apps, {hidden} system entries hidden", found.len())?;
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Info { app, json } => match choose(&found, &app) {
            Ok(app) => {
                let app = &apps.complete(app);
                let details = apps
                    .details(&app.id)
                    .map_err(|error| io::Error::other(error.detail))?;
                let size = apps.size(app, || false).unwrap_or(Size::Unknown);
                if json {
                    let mut answer = json!(app);
                    answer["size"] = json!(size);
                    answer["signature"] = json!(details.signature);
                    answer["state"] = json!(details.state);
                    writeln!(out, "{answer:#}")?;
                    return Ok(ExitCode::SUCCESS);
                }
                let unknown = || "unknown".to_owned();
                let or_unknown = |text: &Option<String>| text.clone().unwrap_or_else(unknown);
                let folder = match &details.location {
                    Some(path) if details.is_location_recorded => path.clone(),
                    Some(path) => format!("{path} (worked out, not recorded by the system)"),
                    None => unknown(),
                };
                let signature = match details.signature {
                    Signature::Signed { by } => by,
                    Signature::NotSigned => "not signed".into(),
                    Signature::Invalid => "not valid".into(),
                    Signature::Unknown => unknown(),
                };
                let running = match details.state {
                    RunState::Running => "yes",
                    RunState::NotRunning => "no",
                    RunState::Unknown => "unknown",
                };
                for (label, value) in [
                    ("Name", app.name.clone()),
                    ("Version", or_unknown(&app.version)),
                    ("Publisher", or_unknown(&app.publisher)),
                    ("Installed", or_unknown(&app.installed)),
                    ("For", scope_text(app.scope).into()),
                    ("Folder", folder),
                    ("Size", size_text(size)),
                    ("Signed by", signature),
                    ("Running", running.into()),
                    ("System name", or_unknown(&app.identifier)),
                    ("Id", app.id.as_str().into()),
                ] {
                    writeln!(out, "{label:<12} {value}")?;
                }
                Ok(ExitCode::SUCCESS)
            }
            Err(matches) => {
                if matches.is_empty() {
                    writeln!(messages, "phu: no app is called \"{app}\"")?;
                } else {
                    writeln!(messages, "phu: \"{app}\" is not clear. Did you mean:")?;
                    for app in matches {
                        let (id, scope) = (app.id.as_str(), scope_text(app.scope));
                        writeln!(messages, "  {id}  {} ({scope})", app.name)?;
                    }
                }
                Ok(ExitCode::from(2))
            }
        },
    }
}

/// Finds the one app that is meant. It never guesses: without exactly one app with this id or this
/// whole name, it returns the ones that come close.
fn choose<'a>(apps: &'a [App], wanted: &str) -> Result<&'a App, Vec<&'a App>> {
    let wanted = wanted.trim();
    if let Some(app) = apps.iter().find(|app| app.id.as_str() == wanted) {
        return Ok(app);
    }
    let wanted = wanted.to_lowercase();
    let same: Vec<_> = apps
        .iter()
        .filter(|app| app.name.to_lowercase() == wanted)
        .collect();
    match same[..] {
        [app] => Ok(app),
        [] => Err(apps
            .iter()
            .filter(|app| !wanted.is_empty() && app.name.to_lowercase().contains(&wanted))
            .collect()),
        _ => Err(same),
    }
}

fn scope_text(scope: Scope) -> &'static str {
    match scope {
        Scope::CurrentUser => "this user",
        Scope::AllUsers => "all users",
    }
}

fn size_text(size: Size) -> String {
    match size {
        Size::Known { bytes } => format!("{bytes} bytes"),
        Size::Partial { bytes } => format!("about {bytes} bytes"),
        Size::Unknown => "size unknown".into(),
    }
}

#[cfg(test)]
mod tests {
    use phu_core::platform::AppPlace;
    use phu_platform::fake::{FakePlatform, app};

    use super::*;

    fn platform() -> FakePlatform {
        FakePlatform {
            all_users: vec![
                app("Harbor Notes", Scope::AllUsers, None),
                app("Harbor Tasks", Scope::AllUsers, None),
                app("Twice", Scope::AllUsers, None),
            ],
            current_user: vec![app("Twice", Scope::CurrentUser, None)],
            hidden: 5,
            ..FakePlatform::default()
        }
    }

    fn phu(platform: FakePlatform, arguments: &[&str]) -> (ExitCode, String, String) {
        let arguments = Arguments::try_parse_from([&["phu"], arguments].concat()).unwrap();
        let (mut out, mut messages) = (Vec::new(), Vec::new());
        let code = run(arguments, Arc::new(platform), &mut out, &mut messages).unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (code, text(out), text(messages))
    }

    #[test]
    fn the_list_counts_what_is_hidden() {
        let (code, out, messages) = phu(platform(), &["list"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains("Harbor Notes  1.0  (all users)\n"));
        assert!(out.ends_with("4 apps, 5 system entries hidden\n"));
        assert_eq!(messages, "");
    }

    #[test]
    fn a_hole_in_the_list_is_named() {
        let broken = FakePlatform {
            broken: vec![AppPlace::RegistryCurrentUser],
            ..platform()
        };
        let (code, out, messages) = phu(broken, &["list", "--json"]);
        assert_eq!(code, ExitCode::SUCCESS);
        let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(answer["apps"].as_array().unwrap().len(), 3);
        assert!(messages.contains("RegistryCurrentUser could not be read"));
    }

    #[test]
    fn without_any_list_it_fails() {
        let broken = FakePlatform {
            broken: vec![AppPlace::RegistryAllUsers, AppPlace::RegistryCurrentUser],
            ..platform()
        };
        assert_eq!(phu(broken, &["list"]).0, ExitCode::FAILURE);
    }

    #[test]
    fn a_whole_name_is_found_in_any_case() {
        let (code, out, _) = phu(platform(), &["info", "harbor notes"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains("Name         Harbor Notes\n"));
        assert!(out.contains("Signed by    Example Ltd\n"));
    }

    #[test]
    fn an_unclear_name_is_refused_with_a_list() {
        for (wanted, listed) in [("Harbor", 2), ("Twice", 2), ("Nothing", 0), ("", 0)] {
            let (code, out, messages) = phu(platform(), &["info", wanted]);
            assert_eq!(code, ExitCode::from(2), "{wanted}");
            assert_eq!(out, "", "{wanted}");
            assert_eq!(messages.lines().count(), 1 + listed, "{wanted}");
        }
    }

    #[test]
    fn an_id_chooses_between_two_with_the_same_name() {
        let wanted = app("Twice", Scope::CurrentUser, None).id;
        let (code, out, _) = phu(platform(), &["info", wanted.as_str(), "--json"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains("\"scope\": \"currentUser\""));
    }
}
