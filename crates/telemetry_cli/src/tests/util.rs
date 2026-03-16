use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::util::prepare_json_capture_directory;

fn unique_temp_dir(label: &str) -> std::path::PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("unix time")
        .as_nanos();
    std::env::temp_dir().join(format!("ssbu-adaptive-ai-{label}-{unique}"))
}

#[test]
fn prepare_json_capture_directory_clears_root_json_files_only() {
    let root = unique_temp_dir("prepare-json-capture-directory");
    let nested = root.join("nested");
    fs::create_dir_all(&nested).expect("create nested directory");
    fs::write(root.join("stale-a.json"), b"{}").expect("write stale root json");
    fs::write(root.join("keep.txt"), b"keep").expect("write non-json file");
    fs::write(nested.join("nested.json"), b"{}").expect("write nested json");

    prepare_json_capture_directory(&root, "test snapshot").expect("prepare directory");

    assert!(!root.join("stale-a.json").exists());
    assert!(root.join("keep.txt").exists());
    assert!(nested.join("nested.json").exists());

    let _ = fs::remove_dir_all(root);
}
