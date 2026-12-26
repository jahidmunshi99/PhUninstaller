//! Starts the real helper with administrator rights, on the machines of the CI. It works in one
//! folder of its own.
#![cfg(any(windows, target_os = "macos"))]
#![allow(clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::path::Path;
use std::process::Command;

use phu_core::actions::Actions;
use phu_core::elevated::{Operation, Request, Wanted, hash, read_answer};
use phu_core::execute::Why;
use phu_core::model::target::Target;
use phu_platform::Changes;
use uuid::Uuid;

fn helper(request: &Path, hash: &str) -> bool {
    let program = env!("CARGO_BIN_EXE_phu-helper");
    let mut command = if cfg!(windows) {
        // The machines of the CI run everything as administrator.
        Command::new(program)
    } else {
        let mut sudo = Command::new("sudo");
        sudo.args(["-n", program]);
        sudo
    };
    let output = command.arg(request).arg(hash).output().unwrap();
    println!("{}", String::from_utf8_lossy(&output.stdout));
    output.status.success()
}

/// Runs a program of macOS as root, to prepare the test.
fn root(command: &[&str]) {
    let status = Command::new("sudo").arg("-n").args(command).status();
    assert!(status.unwrap().success(), "{command:?}");
}

fn ask(removal: Uuid, operation: Operation, item: Uuid) -> Option<Why> {
    let request = Request {
        id: Uuid::new_v4(),
        removal,
        operation,
    };
    let bytes = serde_json::to_vec(&request).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    fs::write(&file, &bytes).unwrap();
    assert!(!helper(&file, &hash(b"another request")));
    assert!(helper(&file, &hash(&bytes)));
    let answers = Changes.admin_folder().unwrap();
    read_answer(&answers, request.id).unwrap()[&item]
}

#[test]
fn a_folder_goes_to_the_quarantine_comes_back_and_can_be_deleted() {
    if std::env::var_os("PHU_SYSTEM_TESTS").is_none() {
        return;
    }
    let name = format!("PhUninstaller Test {}", std::process::id());
    let data = if cfg!(windows) {
        std::env::var("ProgramData").unwrap()
    } else {
        "/Library/Application Support".into()
    };
    let outer = Path::new(&data).join(name);
    let path = outer.join("Leftover");
    if cfg!(windows) {
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("file"), "content").unwrap();
    } else {
        root(&["mkdir", "-p", path.to_str().unwrap()]);
        let source = tempfile::NamedTempFile::new().unwrap();
        fs::write(&source, "content").unwrap();
        let (from, to) = (source.path(), path.join("file"));
        root(&["cp", from.to_str().unwrap(), to.to_str().unwrap()]);
        root(&["chmod", "644", to.to_str().unwrap()]);
    }
    let target = Target::File(path.clone());
    let id = phu_platform::current().facts(&target).id;

    let (removal, item) = (Uuid::new_v4(), Uuid::new_v4());
    let quarantine = |target: Target| Operation::Quarantine {
        items: vec![Wanted { item, target, id }],
        other_apps: Vec::new(),
    };
    assert_eq!(ask(removal, quarantine(target.clone()), item), None);
    assert!(!path.exists());
    let items = vec![item];
    let back = Operation::PutBack {
        items: items.clone(),
    };
    assert_eq!(ask(removal, back.clone(), item), None);
    assert_eq!(fs::read_to_string(path.join("file")).unwrap(), "content");
    assert_eq!(ask(removal, back, item), Some(Why::Gone));

    assert_eq!(ask(removal, quarantine(target), item), None);
    assert_eq!(ask(removal, Operation::Purge { items }, item), None);
    assert!(!path.exists());
    if cfg!(windows) {
        fs::remove_dir(&outer).unwrap();
    } else {
        root(&["rmdir", outer.to_str().unwrap()]);
    }
}
