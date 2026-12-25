use teasup_protocol::file_transfer::{validate_relative_path, FileTransferError, FileVerifier};
use teasup_protocol::{FileBegin, FileChunk, FileEnd};

fn begin(size: u64) -> FileBegin {
    FileBegin {
        transfer_id: "transfer-1".into(),
        relative_path: "lesson/report.txt".into(),
        size,
    }
}

#[test]
fn verifies_contiguous_chunks_and_sha256() {
    let mut verifier = FileVerifier::new(&begin(3), 10).unwrap();
    verifier
        .chunk(&FileChunk {
            offset: 0,
            data: b"a".to_vec(),
        })
        .unwrap();
    verifier
        .chunk(&FileChunk {
            offset: 1,
            data: b"bc".to_vec(),
        })
        .unwrap();
    verifier
        .finish(&FileEnd {
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
        })
        .unwrap();
}

#[test]
fn rejects_windows_path_escapes_and_device_names() {
    for path in [
        "",
        "../a",
        "a/../b",
        "C:\\file",
        "\\\\server\\file",
        "/file",
        "a//b",
        "a:stream",
        "a./x",
        "NUL.txt",
        "NUL .txt",
        "COM¹.txt",
        "CONOUT$",
        "com1",
        "x\\LPT9.log",
        "a?b",
    ] {
        assert_eq!(
            validate_relative_path(path),
            Err(FileTransferError::Path),
            "{path}"
        );
    }
    assert!(validate_relative_path("lesson\\report.txt").is_ok());
}

#[test]
fn accepts_empty_file_and_rejects_oversized_chunk() {
    let v = FileVerifier::new(&begin(0), 0).unwrap();
    v.finish(&FileEnd {
        sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into(),
    })
    .unwrap();
    let mut v = FileVerifier::new(&begin(5 * 1024 * 1024), 5 * 1024 * 1024).unwrap();
    assert_eq!(
        v.chunk(&FileChunk {
            offset: 0,
            data: vec![0; 4 * 1024 * 1024 + 1]
        }),
        Err(FileTransferError::Chunk)
    );
}

#[test]
fn rejects_bad_offset_size_and_digest() {
    assert!(matches!(
        FileVerifier::new(&begin(11), 10),
        Err(FileTransferError::Size)
    ));
    let mut v = FileVerifier::new(&begin(3), 10).unwrap();
    assert_eq!(
        v.chunk(&FileChunk {
            offset: 1,
            data: b"a".to_vec()
        }),
        Err(FileTransferError::Chunk)
    );
    assert_eq!(
        v.finish(&FileEnd {
            sha256: String::new()
        }),
        Err(FileTransferError::Failed)
    );
    let mut v = FileVerifier::new(&begin(3), 10).unwrap();
    v.chunk(&FileChunk {
        offset: 0,
        data: b"ab".to_vec(),
    })
    .unwrap();
    assert_eq!(
        v.finish(&FileEnd {
            sha256: String::new()
        }),
        Err(FileTransferError::Incomplete)
    );
    let mut v = FileVerifier::new(&begin(3), 10).unwrap();
    v.chunk(&FileChunk {
        offset: 0,
        data: b"abc".to_vec(),
    })
    .unwrap();
    assert_eq!(
        v.finish(&FileEnd {
            sha256: "0".repeat(64)
        }),
        Err(FileTransferError::Digest)
    );
}
