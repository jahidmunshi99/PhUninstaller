//! What `phu` can do.

use std::cell::RefCell;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, PoisonError};

use clap::{Parser, Subcommand};
use phu_core::actions::Actions;
use phu_core::execute::{HistoryState, Removals};
use phu_core::features::FeatureId;
use phu_core::features::apps::{AppRow, Apps};
use phu_core::features::updates::Updates;
use phu_core::jobs::{JobContext, JobEvent};
use phu_core::matching::rules::Confidence;
use phu_core::model::app::{App, RunState, Scope, Signature};
use phu_core::model::size::Size;
use phu_core::plan::store::Plans;
use phu_core::plan::{About, Item, ItemId, ItemKind, Plan};
use phu_core::platform::{Platform, Uninstaller};
use serde_json::{Value, json};

/// Lists installed apps, removes them with what belongs to them, and puts things back.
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
    /// Show what uninstalling an app would take. Nothing is removed
    Plan {
        /// The whole name of the app, or its id from `phu list --json`
        app: String,
        /// Write JSON
        #[arg(long)]
        json: bool,
    },
    /// Uninstall an app and move what belongs to it. Without --yes nothing is removed
    Remove {
        /// The whole name of the app, or its id from `phu list --json`
        app: String,
        /// Really do it, with everything that is marked with [x] in the plan
        #[arg(long)]
        yes: bool,
        /// Leave out the app's own uninstaller, for example because it is broken
        #[arg(long)]
        skip_uninstaller: bool,
    },
    /// List files of apps that are gone. Without --take and --yes nothing is removed
    Leftovers {
        #[command(flatten)]
        choice: Choice,
        /// Also list folders with an unknown owner. Only one of them can be taken at a time
        #[arg(long)]
        expert: bool,
    },
    /// List caches, logs and temporary files. Without --take and --yes nothing is removed
    Cleanup {
        #[command(flatten)]
        choice: Choice,
    },
    /// List old installers in Downloads, plug-ins, and the extensions of browsers. Without --take and
    /// --yes nothing is removed
    Extensions {
        #[command(flatten)]
        choice: Choice,
    },
    /// List what starts by itself, or switch one item. Nothing is deleted
    Startup {
        /// Write JSON
        #[arg(long, conflicts_with_all = ["on", "off"])]
        json: bool,
        /// Switch the item with this whole name on
        #[arg(long, value_name = "NAME", conflicts_with = "off")]
        on: Option<String>,
        /// Switch the item with this whole name off
        #[arg(long, value_name = "NAME")]
        off: Option<String>,
    },
    /// Ask the internet for newer versions of the installed apps. Nothing is installed
    Updates {
        /// Write JSON
        #[arg(long)]
        json: bool,
    },
    /// List what was removed
    History {
        /// Write JSON
        #[arg(long)]
        json: bool,
    },
    /// Put everything of one removal back. Nothing is overwritten
    Restore {
        /// The id from `phu history`
        removal: String,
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

/// What to take of a list.
#[derive(Debug, clap::Args)]
struct Choice {
    /// Write JSON
    #[arg(long)]
    json: bool,
    /// A place from the list, written exactly like there, or the word in front of a group. Can be
    /// given more than once
    #[arg(long, value_name = "PLACE")]
    take: Vec<String>,
    /// Really move them
    #[arg(long, requires = "take", conflicts_with = "json")]
    yes: bool,
}

/// The system that the command works on, and the folder of PhUninstaller.
pub struct Computer {
    /// Reads.
    pub platform: Arc<dyn Platform>,
    /// Changes.
    pub actions: Arc<dyn Actions>,
    /// The folder with the journals.
    pub data: PathBuf,
}

/// Runs a command.
///
/// # Errors
///
/// Only if the answer cannot be written.
pub fn run(
    arguments: Arguments,
    computer: Computer,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let Computer {
        platform,
        actions,
        data,
    } = computer;
    let apps = Arc::new(Apps::new(Arc::clone(&platform)));
    if let Command::Updates { json } = arguments.command {
        return updates(&Updates::new(platform, apps), json, out, messages);
    }
    let plans = Arc::new(Plans::new(Arc::clone(&platform), Arc::clone(&apps)));
    let removals = Removals::new(platform, actions, Arc::clone(&plans), &data);
    match &arguments.command {
        Command::History { json } => return show_history(&removals, *json, out, messages),
        Command::Restore { removal } => return restore(&removals, removal, out, messages),
        Command::Leftovers { choice, expert } => {
            let feature = FeatureId::Leftovers;
            return find(removals, feature, *expert, choice, out, messages);
        }
        Command::Cleanup { choice } => {
            let feature = FeatureId::Cleanup;
            return find(removals, feature, false, choice, out, messages);
        }
        Command::Extensions { choice } => {
            let feature = FeatureId::Extensions;
            return find(removals, feature, false, choice, out, messages);
        }
        Command::Startup { json, on, off } => {
            let wanted = match (on, off) {
                (Some(name), _) => Some((name, true)),
                (None, Some(name)) => Some((name, false)),
                (None, None) => None,
            };
            return startup(&removals, *json, wanted, out, messages);
        }
        _ => {}
    }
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
            Err(matches) => refuse(&app, &matches, messages),
        },
        Command::Plan { app, json } => match choose(&found, &app) {
            Ok(app) => {
                let plan = plans
                    .create(&app.id)
                    .map_err(|error| io::Error::other(error.detail))?;
                show_plan(&plans, &plan, json, out)?;
                Ok(ExitCode::SUCCESS)
            }
            Err(matches) => refuse(&app, &matches, messages),
        },
        Command::Remove {
            app,
            yes,
            skip_uninstaller,
        } => match choose(&found, &app) {
            Ok(app) => {
                let plan = plans
                    .create(&app.id)
                    .map_err(|error| io::Error::other(error.detail))?;
                if yes {
                    remove(removals, &plan, skip_uninstaller, out, messages)
                } else {
                    show_plan(&plans, &plan, false, out)?;
                    writeln!(out, "Nothing was removed. Add --yes to do it.")?;
                    Ok(ExitCode::SUCCESS)
                }
            }
            Err(matches) => refuse(&app, &matches, messages),
        },
        // They need no list of apps and were answered above.
        Command::History { .. }
        | Command::Restore { .. }
        | Command::Leftovers { .. }
        | Command::Cleanup { .. }
        | Command::Extensions { .. }
        | Command::Startup { .. }
        | Command::Updates { .. } => Ok(ExitCode::SUCCESS),
    }
}

/// Lists what a scan finds, and takes what was chosen from it.
fn find(
    removals: Removals,
    feature: FeatureId,
    is_expert: bool,
    choice: &Choice,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let (result, rows) = collect(|job| removals.finder().scan(feature, is_expert, job));
    if let Err(error) = result {
        writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
        return Ok(ExitCode::FAILURE);
    }
    if choice.json {
        writeln!(out, "{:#}", json!(rows))?;
        return Ok(ExitCode::SUCCESS);
    }
    let size_of = |id: &Value| {
        let row = rows
            .iter()
            .find(|row| row["type"] == "size" && row["id"] == *id)?;
        serde_json::from_value(row["size"].clone()).ok()
    };
    let mut chosen: Vec<ItemId> = Vec::new();
    let mut taken = vec![false; choice.take.len()];
    let mut count = 0;
    for row in &rows {
        match row["type"].as_str() {
            Some("group") => {
                let kind = &row["kind"];
                let of_kind = |name: &str| kind[name].as_str().unwrap_or_default();
                let word = kind["category"].as_str().unwrap_or(of_kind("code"));
                writeln!(out, "{word}  {}", of_kind("name"))?;
                for item in row["items"].as_array().into_iter().flatten() {
                    count += 1;
                    let place = item["place"].as_str().unwrap_or_default();
                    let wanted = choice.take.iter().position(|it| it == place || it == word);
                    if let Some(index) = wanted {
                        taken[index] = true;
                        chosen.extend(serde_json::from_value(item["id"].clone()));
                    }
                    let mark = if wanted.is_some() { 'x' } else { ' ' };
                    let size = size_of(&item["id"]).map_or("-".into(), size_text);
                    writeln!(out, "    [{mark}] {place}  {size}")?;
                }
            }
            Some("summary") => {
                for (field, text) in [
                    ("openApps", "is open, so its caches are not listed"),
                    ("unreadable", "could not be read"),
                ] {
                    for name in row[field].as_array().into_iter().flatten() {
                        writeln!(messages, "phu: {} {text}", name.as_str().unwrap_or("?"))?;
                    }
                }
                if row["isCertain"] == false {
                    writeln!(
                        messages,
                        "phu: the system cannot search for apps now, so check that no app is in \
                         an unusual folder"
                    )?;
                }
            }
            Some("browser") => {
                let text = |name: &str| row[name].as_str().unwrap_or("?");
                writeln!(out, "{}  {}", text("browser"), text("profile"))?;
                for it in row["extensions"].as_array().into_iter().flatten() {
                    let name = it["name"].as_str().unwrap_or("?");
                    let version = it["version"].as_str().unwrap_or("-");
                    let end = if it["isOn"] == false { "  off" } else { "" };
                    writeln!(out, "    {name}  {version}{end}")?;
                }
            }
            Some("bin") => {
                let size = serde_json::from_value(row["size"].clone()).unwrap_or(Size::Unknown);
                writeln!(out, "In the bin of the system: {}", size_text(size))?;
            }
            _ => {}
        }
    }
    writeln!(out, "{count} items")?;
    if let Some(index) = taken.iter().position(|it| !it) {
        writeln!(messages, "phu: not in the list: {}", choice.take[index])?;
        return Ok(ExitCode::from(2));
    }
    if !choice.yes {
        writeln!(
            out,
            "Nothing was removed. Name places with --take and add --yes to do it."
        )?;
        return Ok(ExitCode::SUCCESS);
    }
    match removals.finder().choose(feature, &chosen) {
        Ok(plan) => remove(removals, &plan, false, out, messages),
        Err(error) => {
            writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
            Ok(ExitCode::FAILURE)
        }
    }
}

/// Lists what starts by itself, or switches one item.
fn startup(
    removals: &Removals,
    as_json: bool,
    wanted: Option<(&String, bool)>,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let (result, rows) = collect(|job| removals.list_startup(job));
    if let Err(error) = result {
        writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
        return Ok(ExitCode::FAILURE);
    }
    if as_json {
        writeln!(out, "{:#}", json!(rows))?;
        return Ok(ExitCode::SUCCESS);
    }
    for row in &rows {
        for place in row["unreadable"].as_array().into_iter().flatten() {
            let place = place.as_str().unwrap_or("?");
            writeln!(messages, "phu: {place} could not be read")?;
        }
    }
    let items: Vec<&Value> = rows.iter().filter(|row| row["type"] == "item").collect();
    let Some((name, is_on)) = wanted else {
        for item in &items {
            let text = |name: &str| item[name].as_str().unwrap_or("-");
            let missing = if item["isMissing"] == true {
                "  (missing)"
            } else {
                ""
            };
            let state = text("state");
            let (name, source, scope) = (text("name"), text("source"), text("scope"));
            let command = text("command");
            writeln!(
                out,
                "{state:<8}{name}  ({source}, {scope})  {command}{missing}"
            )?;
        }
        writeln!(out, "{} items", items.len())?;
        return Ok(ExitCode::SUCCESS);
    };
    let named: Vec<_> = items.iter().filter(|it| it["name"] == **name).collect();
    let [item] = named[..] else {
        writeln!(messages, "phu: {} items are called {name}", named.len())?;
        return Ok(ExitCode::from(2));
    };
    let id: ItemId = serde_json::from_value(item["id"].clone())?;
    let switched = match removals.switch_startup(&id, is_on) {
        Ok(switched) => json!(switched),
        Err(error) => {
            writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
            return Ok(ExitCode::FAILURE);
        }
    };
    let state = switched["state"].as_str().unwrap_or("unknown");
    writeln!(out, "{state:<8}{name}")?;
    match switched["left"].as_str() {
        None => Ok(ExitCode::SUCCESS),
        Some(why) => {
            writeln!(messages, "phu: it was not switched ({why})")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

/// Lists newer versions, and what was not checked.
fn updates(
    updates: &Updates,
    as_json: bool,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let (result, rows) = collect(|job| updates.scan(job));
    if let Err(error) = result {
        writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
        return Ok(ExitCode::FAILURE);
    }
    if as_json {
        writeln!(out, "{:#}", json!(rows))?;
        return Ok(ExitCode::SUCCESS);
    }
    for row in &rows {
        let text = |name: &str| row[name].as_str().unwrap_or("?");
        if row["type"] == "update" {
            let (name, installed, newest) = (text("name"), text("installed"), text("newest"));
            writeln!(out, "{name}  {installed} -> {newest}  ({})", text("source"))?;
            continue;
        }
        let names = |field: &str| -> Vec<&str> {
            let list = row[field].as_array().into_iter().flatten();
            list.filter_map(Value::as_str).collect()
        };
        for source in names("failed") {
            writeln!(messages, "phu: {source} did not answer")?;
        }
        let unknown = names("notChecked");
        writeln!(
            out,
            "{} newer versions, {} apps up to date, {} not checked: {}",
            rows.len() - 1,
            row["current"].as_array().map_or(0, Vec::len),
            unknown.len(),
            unknown.join(", ")
        )?;
    }
    Ok(ExitCode::SUCCESS)
}

/// Does the work of a job here and returns its rows.
fn collect<T>(work: impl FnOnce(&JobContext) -> T) -> (T, Vec<Value>) {
    let (sender, events) = channel();
    let sender = Mutex::new(sender);
    let job = JobContext::here(move |event| {
        let sender = sender.lock().unwrap_or_else(PoisonError::into_inner);
        // The other end is here and still open.
        let _ = sender.send(event);
    });
    let result = work(&job);
    drop(job);
    let rows = events.into_iter().filter_map(|event| match event {
        JobEvent::Partial { rows } => Some(rows),
        _ => None,
    });
    (result, rows.flatten().collect())
}

/// Carries out the ticked part of a plan and says what happened to every item.
fn remove(
    removals: Removals,
    plan: &Plan,
    skip_uninstaller: bool,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let items: Vec<_> = plan
        .items
        .iter()
        .filter(|item| item.is_ticked)
        .map(|item| item.id.clone())
        .collect();
    let (result, rows) = collect(|job| removals.execute(&plan.id, &items, skip_uninstaller, job));
    let mut left = 0;
    for row in rows {
        let text = |name: &str| row[name].as_str().unwrap_or_default().to_owned();
        match row["type"].as_str() {
            Some("item") if row["left"].is_null() => writeln!(out, "moved  {}", text("place"))?,
            Some("item") if row["left"] == "gone" => writeln!(out, "gone   {}", text("place"))?,
            Some("item") => {
                left += 1;
                writeln!(out, "left   {} ({})", text("place"), text("left"))?;
            }
            _ => {}
        }
    }
    if let Err(error) = result {
        writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
        return Ok(ExitCode::FAILURE);
    }
    writeln!(
        out,
        "`phu history` lists it, and `phu restore` puts it back."
    )?;
    Ok(if left == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn show_history(
    removals: &Removals,
    as_json: bool,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let history = match removals.history() {
        Ok(history) => history,
        Err(error) => {
            writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
            return Ok(ExitCode::FAILURE);
        }
    };
    if as_json {
        writeln!(out, "{:#}", json!(history))?;
        return Ok(ExitCode::SUCCESS);
    }
    for entry in &history.entries {
        let title = match (entry.about, entry.app_name.as_str()) {
            (About::App, name) => name.to_owned(),
            (About::Leftovers, "") => "leftovers of several apps".into(),
            (About::Leftovers, name) => format!("leftovers of {name}"),
            (About::Cleanup, _) => "cleanup".into(),
            (About::Extensions, _) => "installers and plug-ins".into(),
        };
        writeln!(out, "{}  {}  {title}", entry.id, entry.date)?;
        for item in &entry.items {
            let state = match item.state {
                HistoryState::Moved => "moved ",
                HistoryState::Returned => "back  ",
                HistoryState::Gone => "gone  ",
            };
            writeln!(out, "    {state} {}", item.place)?;
        }
    }
    if history.unreadable > 0 {
        writeln!(
            messages,
            "phu: {} journals not readable",
            history.unreadable
        )?;
    }
    writeln!(out, "{} removals", history.entries.len())?;
    Ok(ExitCode::SUCCESS)
}

fn restore(
    removals: &Removals,
    removal: &str,
    out: &mut dyn Write,
    messages: &mut dyn Write,
) -> io::Result<ExitCode> {
    let result = removals.history().and_then(|history| {
        let entry = history
            .entries
            .into_iter()
            .find(|entry| entry.id == removal);
        let items: Vec<_> = entry
            .into_iter()
            .flat_map(|entry| entry.items)
            .filter(|item| item.state == HistoryState::Moved)
            .collect();
        let ids: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
        Ok((removals.put_back(removal, &ids)?, items))
    });
    let (returned, items) = match result {
        Ok(result) => result,
        Err(error) => {
            writeln!(messages, "phu: {:?}. {}", error.code, error.detail)?;
            return Ok(ExitCode::FAILURE);
        }
    };
    for it in &returned {
        let item = items.iter().find(|item| item.id == it.id);
        let place = item.map_or("", |item| &item.place);
        match it.left {
            None => writeln!(out, "back   {place}")?,
            Some(why) => writeln!(out, "left   {place} ({why:?})")?,
        }
    }
    let is_whole = returned.iter().all(|it| it.left.is_none());
    Ok(if is_whole {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Says that a name is not enough, and what comes close.
fn refuse(wanted: &str, matches: &[&App], messages: &mut dyn Write) -> io::Result<ExitCode> {
    if matches.is_empty() {
        writeln!(messages, "phu: no app is called \"{wanted}\"")?;
    } else {
        writeln!(messages, "phu: \"{wanted}\" is not clear. Did you mean:")?;
        for app in matches {
            let (id, scope) = (app.id.as_str(), scope_text(app.scope));
            writeln!(messages, "  {id}  {} ({scope})", app.name)?;
        }
    }
    Ok(ExitCode::from(2))
}

fn show_plan(plans: &Plans, plan: &Plan, as_json: bool, out: &mut dyn Write) -> io::Result<()> {
    let size = |item: &Item| (item.kind == ItemKind::File).then(|| plans.size(&item.target));
    if as_json {
        let mut answer = json!(plan);
        for (index, item) in plan.items.iter().enumerate() {
            answer["items"][index]["size"] = json!(size(item));
        }
        return writeln!(out, "{answer:#}");
    }
    writeln!(out, "Uninstalling {} would do this.", plan.app_name)?;
    writeln!(out, "This is a preview. Nothing is removed.\n")?;
    match &plan.uninstaller {
        Some(Uninstaller::Command { command, .. }) => {
            writeln!(out, "Run its own uninstaller: {command}")?;
        }
        Some(Uninstaller::Missing { command }) => {
            writeln!(out, "Its own uninstaller is missing: {command}")?;
        }
        Some(Uninstaller::Store) => writeln!(out, "Windows removes the package")?,
        None => {}
    }
    for item in &plan.items {
        let mark = if item.is_ticked { "x" } else { " " };
        let confidence = match item.confidence {
            Confidence::Exact => "exact",
            Confidence::Likely => "likely",
            Confidence::Weak => "weak",
        };
        let size = size(item).map_or("registry key".into(), size_text);
        writeln!(out, "[{mark}] {}", item.place)?;
        let reason = &item.reason;
        write!(out, "    {confidence}, {reason:?}, {size}")?;
        if item.needs_admin {
            write!(out, ", needs administrator rights")?;
        }
        if !item.shared_with.is_empty() {
            write!(out, ", also used by {}", item.shared_with.join(", "))?;
        }
        if item.holds_data {
            write!(out, ", may hold your own data")?;
        }
        writeln!(out)?;
    }
    for place in &plan.unreadable {
        writeln!(out, "Not readable: {place}")?;
    }
    if !plan.is_list_complete {
        writeln!(out, "The app list has a hole, so nothing is ticked.")?;
    }
    let ticked = plan.items.iter().filter(|item| item.is_ticked).count();
    let (all, refused) = (plan.items.len(), plan.refused);
    writeln!(
        out,
        "\n{all} items, {ticked} ticked, {refused} refused by the safety rules"
    )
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
    use std::path::Path;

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
        let folder = tempfile::tempdir().unwrap();
        phu_at(&Arc::new(platform), folder.path(), arguments)
    }

    fn phu_at(
        platform: &Arc<FakePlatform>,
        data: &Path,
        arguments: &[&str],
    ) -> (ExitCode, String, String) {
        let arguments = Arguments::try_parse_from([&["phu"], arguments].concat()).unwrap();
        let (mut out, mut messages) = (Vec::new(), Vec::new());
        let computer = Computer {
            platform: platform.clone(),
            actions: platform.clone(),
            data: data.into(),
        };
        let code = run(arguments, computer, &mut out, &mut messages).unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (code, text(out), text(messages))
    }

    #[test]
    fn an_app_is_removed_only_with_yes_and_can_be_put_back() {
        let folder = tempfile::tempdir().unwrap();
        let place = r"C:\Users\Sam\AppData\Local\Harbor Notes";
        let computer = Arc::new(FakePlatform {
            files: vec![format!(r"{place}\file")],
            ..platform()
        });
        let phu = |arguments: &[&str]| phu_at(&computer, folder.path(), arguments);

        let (code, out, _) = phu(&["remove", "Harbor Notes"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.ends_with("Add --yes to do it.\n"));
        assert!(computer.is_there(place));
        assert!(phu(&["history"]).1.ends_with("0 removals\n"));

        let (code, out, _) = phu(&["remove", "Harbor Notes", "--yes"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains(&format!("moved  {place}\n")));
        assert!(!computer.is_there(place));

        let (_, out, _) = phu(&["history", "--json"]);
        let history: serde_json::Value = serde_json::from_str(&out).unwrap();
        let id = history["entries"][0]["id"].as_str().unwrap();
        let (code, out, _) = phu(&["restore", id]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(out, format!("back   {place}\n"));
        assert!(computer.is_there(place));
        assert_eq!(phu(&["restore", "nothing"]).0, ExitCode::FAILURE);
    }

    #[test]
    fn a_leftover_is_taken_only_by_its_place_and_with_yes() {
        let folder = tempfile::tempdir().unwrap();
        let place = r"C:\Users\Sam\AppData\Local\Harbor Notes";
        let known = r"C:\Users\Sam\AppData\Local\Zebra";
        let mut computer = FakePlatform {
            files: vec![format!(r"{place}\file"), format!(r"{known}\file")],
            broken_apps: ["Harbor Notes".to_owned()].into(),
            elsewhere: Some(Vec::new()),
            ..platform()
        };
        computer.all_users.retain(|app| app.name == "Harbor Notes");
        let computer = Arc::new(computer);
        let phu = |arguments: &[&str]| phu_at(&computer, folder.path(), arguments);

        let (code, out, _) = phu(&["leftovers", "--take", place]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains(&format!("brokenEntry  Harbor Notes\n    [x] {place}")));
        assert!(!out.contains(known));
        assert!(phu(&["leftovers", "--expert"]).1.contains(known));
        assert!(computer.is_there(place));
        let (code, _, messages) = phu(&["leftovers", "--take", known, "--yes"]);
        assert_eq!(code, ExitCode::from(2));
        assert!(messages.contains("not in the list"));

        let (code, out, messages) = phu(&["leftovers", "--take", place, "--yes"]);
        assert_eq!(code, ExitCode::SUCCESS, "{messages}");
        assert!(out.contains(&format!("moved  {place}\n")));
        assert!(!computer.is_there(place) && computer.is_there(known));
        assert!(phu(&["history"]).1.contains("leftovers of Harbor Notes"));
    }

    #[test]
    fn a_startup_item_is_switched_by_its_whole_name() {
        use phu_core::features::startup::{StartupEntry, StartupPlace, StartupState};
        use phu_core::model::target::Hive;
        let folder = tempfile::tempdir().unwrap();
        let entry = |hive, name: &str| StartupEntry {
            place: StartupPlace::RunKey {
                hive,
                is_32_bit: false,
                name: name.into(),
            },
            name: name.into(),
            command: Some("notes.exe".into()),
            program: None,
            scope: Scope::CurrentUser,
            state: StartupState::On,
            is_at_start: true,
            fixed: None,
        };
        let computer = Arc::new(FakePlatform {
            startup: vec![
                entry(Hive::CurrentUser, "Notes"),
                entry(Hive::CurrentUser, "Twice"),
                entry(Hive::AllUsers, "Twice"),
            ],
            ..platform()
        });
        let phu = |arguments: &[&str]| phu_at(&computer, folder.path(), arguments);
        let line = "Notes  (registry, currentUser)  notes.exe";
        assert!(phu(&["startup"]).1.starts_with(&format!("on      {line}")));
        assert_eq!(phu(&["startup", "--off", "Notes"]).1, "off     Notes\n");
        assert!(phu(&["startup"]).1.starts_with(&format!("off     {line}")));
        assert_eq!(phu(&["startup", "--on", "Notes"]).0, ExitCode::SUCCESS);
        for name in ["Twice", "notes"] {
            assert_eq!(phu(&["startup", "--off", name]).0, ExitCode::from(2));
        }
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
    fn a_plan_says_that_it_is_only_a_preview() {
        let computer = FakePlatform {
            files: vec![
                r"C:\ProgramData\Harbor Notes\file".into(),
                r"C:\ProgramData\Harbor Notes Cache\file".into(),
            ],
            ..platform()
        };
        let (code, out, _) = phu(computer, &["plan", "Harbor Notes"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains("Nothing is removed."));
        assert!(out.contains("[x] C:\\ProgramData\\Harbor Notes\n"));
        assert!(out.contains("[ ] C:\\ProgramData\\Harbor Notes Cache\n"));
        assert!(out.ends_with("2 items, 1 ticked, 0 refused by the safety rules\n"));
        assert_eq!(phu(platform(), &["plan", "Harbor"]).0, ExitCode::from(2));
    }

    #[test]
    fn an_id_chooses_between_two_with_the_same_name() {
        let wanted = app("Twice", Scope::CurrentUser, None).id;
        let (code, out, _) = phu(platform(), &["info", wanted.as_str(), "--json"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains("\"scope\": \"currentUser\""));
    }
}
