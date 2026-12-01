//! End-to-end through the public core API: first run in a new folder, add a
//! Thai contact, restart, find it, then move the data to another folder.

use contact_tray_core::config::{
    check_data_dir, copy_data, load_config, save_config, AppConfig, DirCheck, DirChoice,
};
use contact_tray_core::library::Library;
use contact_tray_core::model::{AddOutcome, ContactInput};

#[test]
fn first_run_add_restart_find_then_move_folder() {
    let root = tempfile::tempdir().unwrap();
    let config_dir = root.path().join("config");
    let data_dir = root.path().join("ข้อมูล").join("Contact Tray");

    // First run: "Create new" in a folder that does not exist yet.
    assert_eq!(
        check_data_dir(&data_dir, DirChoice::CreateNew),
        DirCheck::Ready
    );
    let cfg = AppConfig {
        data_dir: Some(data_dir.clone()),
        ..AppConfig::default()
    };
    save_config(&config_dir, &cfg).unwrap();

    let dir = load_config(&config_dir).data_dir.unwrap();
    let (mut lib, notice) = Library::open(dir).unwrap();
    assert!(notice.is_none());
    let AddOutcome::Added(added) = lib
        .add(ContactInput {
            name: "สมชาย ใจดี".into(),
            emails: vec!["somchai@acme.example".into()],
            ..Default::default()
        })
        .unwrap()
    else {
        panic!("expected a new contact");
    };
    drop(lib);

    // Restart: config and data are read back from disk.
    let cfg = load_config(&config_dir);
    assert_eq!(cfg.data_dir.as_deref(), Some(data_dir.as_path()));
    let (lib, notice) = Library::open(cfg.data_dir.clone().unwrap()).unwrap();
    assert!(notice.is_none());
    assert_eq!(lib.search("สมชาย", 10), vec![added.clone()]);
    assert_eq!(lib.search("SOMCHAI@ACME.EXAMPLE", 10), vec![added.clone()]);
    drop(lib);

    // Move to a new folder (as "Change data folder" does); the old one stays.
    let moved = root.path().join("OneDrive").join("Contacts");
    copy_data(&data_dir, &moved).unwrap();
    assert_eq!(
        check_data_dir(&moved, DirChoice::UseExisting),
        DirCheck::Ready
    );
    let (lib, notice) = Library::open(moved).unwrap();
    assert!(notice.is_none());
    assert_eq!(lib.search("ใจดี", 10), vec![added]);
    assert!(data_dir.join("contacts.json").is_file());
}
