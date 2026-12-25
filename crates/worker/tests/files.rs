#![cfg(windows)]

use teasup_protocol::{FileBegin, FileChunk, FileEnd};
use teasup_worker::files::Receiver;

fn begin(name: &str) -> FileBegin {
    FileBegin {
        transfer_id: "test".into(),
        relative_path: name.into(),
        size: 3,
    }
}
fn end() -> FileEnd {
    FileEnd {
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
    }
}
fn dir() -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("teasup-files-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&p).unwrap();
    p
}

#[test]
fn publishes_only_after_verified_complete_transfer() {
    let root = dir();
    let mut receiver = Receiver::new(&root, &begin("example.txt"), 16).unwrap();
    receiver
        .chunk(&FileChunk {
            offset: 0,
            data: b"abc".to_vec(),
        })
        .unwrap();
    assert!(!root.join("example.txt").exists());
    receiver.finish(&end()).unwrap();
    assert_eq!(std::fs::read(root.join("example.txt")).unwrap(), b"abc");
    std::fs::remove_file(root.join("example.txt")).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn invalid_digest_and_existing_destination_never_replace_file() {
    let root = dir();
    std::fs::write(root.join("example.txt"), b"original").unwrap();
    let mut receiver = Receiver::new(&root, &begin("example.txt"), 16).unwrap();
    receiver
        .chunk(&FileChunk {
            offset: 0,
            data: b"abc".to_vec(),
        })
        .unwrap();
    assert!(receiver.finish(&end()).is_err());
    assert_eq!(std::fs::read(root.join("example.txt")).unwrap(), b"original");
    let mut receiver = Receiver::new(&root, &begin("another.txt"), 16).unwrap();
    receiver
        .chunk(&FileChunk {
            offset: 0,
            data: b"abc".to_vec(),
        })
        .unwrap();
    assert!(receiver
        .finish(&FileEnd {
            sha256: "0".repeat(64)
        })
        .is_err());
    assert!(!root.join("another.txt").exists());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
    std::fs::remove_file(root.join("example.txt")).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn rejects_nested_and_traversal_paths() {
    let root = dir();
    for path in ["../escape", "nested/file", "C:\\escape"] {
        assert!(Receiver::new(&root, &begin(path), 16).is_err());
    }
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn cancelled_transfer_removes_temporary_file_and_holds_directory() {
    let root = dir();
    let moved = root.with_extension("moved");
    let receiver = Receiver::new(&root, &begin("example.txt"), 16).unwrap();
    assert!(std::fs::rename(&root, &moved).is_err());
    drop(receiver);
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn crash_cleanup_child() {
    let Some(root) = std::env::var_os("TEASUP_TEST_CRASH_ROOT") else {
        return;
    };
    let _receiver = Receiver::new(std::path::Path::new(&root), &begin("example.txt"), 16).unwrap();
    use std::io::Write;
    println!("TEASUP_TEMP_READY");
    std::io::stdout().flush().unwrap();
    loop {
        std::thread::park();
    }
}

#[test]
fn killed_process_releases_and_deletes_pending_temp() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    let root = dir();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "crash_cleanup_child", "--nocapture"])
        .env("TEASUP_TEST_CRASH_ROOT", &root)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut ready = false;
    for line in BufReader::new(stdout).lines() {
        if line.unwrap().contains("TEASUP_TEMP_READY") {
            ready = true;
            break;
        }
    }
    assert!(ready, "child did not create its temporary file");
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir(root).unwrap();
}
