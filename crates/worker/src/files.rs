//! Local receiving primitive. Not exposed to IPC or remote callers yet.
//! The caller must provide an explicitly trusted, existing local root.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf, Prefix};

use teasup_protocol::file_transfer::{validate_relative_path, FileVerifier};
use teasup_protocol::{FileBegin, FileChunk, FileEnd};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::CreateHardLinkW;

const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;

/// A dedicated helper accepts one transfer into the current user's Documents.
/// This local IPC entry point is not a remotely accessible service route.
pub async fn serve<S>(stream: S, cfg: &crate::WorkerConfig) -> teasup_common::Result<()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    require_user_process().map_err(teasup_common::Error::Io)?;
    let root = documents_directory().map_err(teasup_common::Error::Io)?;
    serve_at_root(stream, cfg, &root).await
}

fn documents_directory() -> io::Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    unsafe {
        let value =
            SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None).map_err(io::Error::other)?;
        let text = std::ffi::OsString::from_wide(value.as_wide());
        CoTaskMemFree(Some(value.0.cast()));
        Ok(PathBuf::from(text))
    }
}

async fn serve_at_root<S>(mut stream: S, cfg: &crate::WorkerConfig, root: &Path) -> teasup_common::Result<()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    use teasup_protocol::{
        pb::{file_frame::Kind, ipc_frame::Body},
        IpcFrame,
    };
    teasup_ipc::send_frame(&mut stream, &crate::hello_frame(cfg.session_id, &cfg.token)).await?;
    let mut receiver: Option<Receiver> = None;
    loop {
        let frame = teasup_ipc::recv_file(&mut stream).await?;
        let Some(Body::File(file)) = frame.body else {
            return Err(crate::invalid("expected file"));
        };
        let completed = matches!(file.kind, Some(Kind::End(_)));
        let result = match file.kind {
            Some(Kind::Begin(begin)) if receiver.is_none() => Receiver::new(root, &begin, MAX_FILE_BYTES)
                .map(|r| {
                    receiver = Some(r);
                }),
            Some(Kind::Chunk(chunk)) => receiver
                .as_mut()
                .ok_or_else(|| invalid("file not started"))
                .and_then(|r| r.chunk(&chunk)),
            Some(Kind::End(end)) => receiver
                .take()
                .ok_or_else(|| invalid("file not started"))
                .and_then(|r| r.finish(&end)),
            _ => Err(invalid("unexpected file frame")),
        };
        let message = result
            .as_ref()
            .map(|_| "ok".to_owned())
            .unwrap_or_else(|error| error.to_string());
        let reply = IpcFrame {
            seq: frame.seq,
            body: Some(Body::Envelope(teasup_protocol::response(
                &frame.seq.to_string(),
                if result.is_ok() { 0 } else { -1 },
                &message,
                vec![],
            ))),
        };
        teasup_ipc::send_frame(&mut stream, &reply).await?;
        if let Err(error) = result {
            return Err(teasup_common::Error::Io(error));
        }
        if completed {
            return Ok(());
        }
    }
}

const BACKUP_SEMANTICS: u32 = 0x0200_0000;
const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const REPARSE_POINT: u32 = 0x400;
const READ_ATTRIBUTES: u32 = 0x80;
const GENERIC_WRITE_AND_DELETE: u32 = 0x4001_0000;
const DELETE_ON_CLOSE: u32 = 0x0400_0000;

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.to_string())
}

fn require_user_process() -> io::Result<()> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Security::{
        GetTokenInformation, IsWellKnownSid, TokenUser, WinLocalServiceSid, WinLocalSystemSid,
        WinNetworkServiceSid, TOKEN_QUERY, TOKEN_USER,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).map_err(io::Error::other)?;
        let mut size = 0;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut size);
        let mut buffer = vec![0usize; (size as usize).div_ceil(std::mem::size_of::<usize>())];
        let result = if size == 0 {
            Err(io::Error::other("cannot identify process user"))
        } else {
            GetTokenInformation(
                token,
                TokenUser,
                Some(buffer.as_mut_ptr().cast()),
                size,
                &mut size,
            )
            .map_err(io::Error::other)
        };
        let _ = CloseHandle(token);
        result?;
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        if [WinLocalSystemSid, WinLocalServiceSid, WinNetworkServiceSid]
            .into_iter()
            .any(|sid| IsWellKnownSid(user.User.Sid, sid).as_bool())
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "file receiver requires a user process",
            ));
        }
        Ok(())
    }
}

/// Keeps every component open without share-delete until publication.
fn lock_root(root: &Path) -> io::Result<Vec<File>> {
    let mut components = root.components();
    if !matches!(components.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
        || !matches!(components.next(), Some(Component::RootDir))
        || components.any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(invalid("root must be an absolute local disk path"));
    }
    let mut paths: Vec<_> = root.ancestors().collect();
    paths.reverse();
    let mut handles = Vec::with_capacity(paths.len());
    for path in paths {
        let file = OpenOptions::new()
            .read(true)
            .access_mode(READ_ATTRIBUTES)
            .share_mode(3)
            .custom_flags(BACKUP_SEMANTICS | OPEN_REPARSE_POINT)
            .open(path)?;
        let meta = file.metadata()?;
        if !meta.is_dir() || meta.file_attributes() & REPARSE_POINT != 0 {
            return Err(invalid("root includes a reparse point or non-directory"));
        }
        handles.push(file);
    }
    Ok(handles)
}

/// A single file written to a new temporary file under an already trusted root.
/// Only one-component file names and create-new publication are supported.
pub struct Receiver {
    _root_handles: Vec<File>,
    root: PathBuf,
    temp: File,
    temp_path: PathBuf,
    verifier: Option<FileVerifier>,
    destination: String,
    failed: bool,
}

impl Receiver {
    pub fn new(root: &Path, begin: &FileBegin, max_size: u64) -> io::Result<Self> {
        require_user_process()?;
        validate_relative_path(&begin.relative_path).map_err(invalid)?;
        if begin.relative_path.contains(['/', '\\']) {
            return Err(invalid("nested destinations are not supported"));
        }
        let verifier = FileVerifier::new(begin, max_size).map_err(invalid)?;
        let handles = lock_root(root)?;
        let name = format!(".teasup-{}.tmp", uuid::Uuid::new_v4());
        let temp_path = root.join(name);
        let temp = OpenOptions::new()
            .write(true)
            .access_mode(GENERIC_WRITE_AND_DELETE)
            .share_mode(0)
            .custom_flags(DELETE_ON_CLOSE)
            .create_new(true)
            .open(&temp_path)?;
        Ok(Self {
            _root_handles: handles,
            root: root.to_path_buf(),
            temp,
            temp_path,
            verifier: Some(verifier),
            destination: begin.relative_path.clone(),
            failed: false,
        })
    }

    pub fn chunk(&mut self, chunk: &FileChunk) -> io::Result<()> {
        if self.failed {
            return Err(invalid("transfer failed"));
        }
        if let Err(error) = self.verifier.as_mut().expect("verifier exists").chunk(chunk) {
            self.failed = true;
            return Err(invalid(error));
        }
        if let Err(error) = self.temp.write_all(&chunk.data) {
            self.failed = true;
            return Err(error);
        }
        Ok(())
    }

    pub fn finish(mut self, end: &FileEnd) -> io::Result<()> {
        if self.failed {
            return Err(invalid("transfer failed"));
        }
        self.verifier
            .take()
            .expect("verifier exists")
            .finish(end)
            .map_err(invalid)?;
        self.temp.sync_all()?;
        self.publish()?;
        Ok(())
    }

    fn publish(&self) -> io::Result<()> {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        let destination = self.root.join(&self.destination);
        let name: Vec<u16> = destination.as_os_str().encode_wide().chain(Some(0)).collect();
        let source: Vec<u16> = self.temp_path.as_os_str().encode_wide().chain(Some(0)).collect();
        // The temporary name stays delete-on-close throughout publication. A hard link
        // publishes the already verified file without replacing an existing destination.
        unsafe { CreateHardLinkW(PCWSTR(name.as_ptr()), PCWSTR(source.as_ptr()), None) }
            .map_err(io::Error::other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use teasup_protocol::{
        pb::{envelope, file_frame::Kind, ipc_frame::Body},
        FileFrame, IpcFrame,
    };

    #[test]
    fn publication_crash_child() {
        let Some(root) = std::env::var_os("TEASUP_PUBLICATION_CRASH_ROOT") else {
            return;
        };
        let mut receiver = Receiver::new(
            Path::new(&root),
            &FileBegin {
                transfer_id: "test".into(),
                relative_path: "result.txt".into(),
                size: 3,
            },
            16,
        )
        .unwrap();
        receiver
            .chunk(&FileChunk {
                offset: 0,
                data: b"abc".to_vec(),
            })
            .unwrap();
        receiver
            .verifier
            .take()
            .unwrap()
            .finish(&FileEnd {
                sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            })
            .unwrap();
        receiver.temp.sync_all().unwrap();
        if std::env::var_os("TEASUP_PUBLICATION_AFTER_LINK").is_some() {
            receiver.publish().unwrap();
        }
        println!("TEASUP_PUBLICATION_READY");
        std::io::stdout().flush().unwrap();
        loop {
            std::thread::park();
        }
    }

    #[test]
    fn process_death_at_publication_preserves_only_completed_result() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        for after_link in [false, true] {
            let root = std::env::temp_dir().join(format!("teasup-publish-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&root).unwrap();
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .args(["--exact", "files::tests::publication_crash_child", "--nocapture"])
                .env("TEASUP_PUBLICATION_CRASH_ROOT", &root)
                .stdout(Stdio::piped());
            if after_link {
                command.env("TEASUP_PUBLICATION_AFTER_LINK", "1");
            }
            let mut child = command.spawn().unwrap();
            let ready = BufReader::new(child.stdout.take().unwrap())
                .lines()
                .any(|line| line.unwrap().contains("TEASUP_PUBLICATION_READY"));
            assert!(ready, "child did not reach publication checkpoint");
            child.kill().unwrap();
            child.wait().unwrap();
            let entries: Vec<_> = std::fs::read_dir(&root).unwrap().collect();
            if after_link {
                assert_eq!(entries.len(), 1);
                assert_eq!(std::fs::read(root.join("result.txt")).unwrap(), b"abc");
                std::fs::remove_file(root.join("result.txt")).unwrap();
            } else {
                assert!(entries.is_empty());
            }
            std::fs::remove_dir(root).unwrap();
        }
    }

    #[tokio::test]
    async fn helper_accepts_verified_file_through_ipc() {
        let root = std::env::temp_dir().join(format!("teasup-helper-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let helper_root = root.clone();
        let (mut client, helper) = tokio::io::duplex(8192);
        let task = tokio::spawn(async move {
            let cfg = crate::WorkerConfig {
                session_id: 1,
                pipe: String::new(),
                token: "token".into(),
            };
            serve_at_root(helper, &cfg, &helper_root).await
        });
        let hello = teasup_ipc::recv_frame(&mut client).await.unwrap();
        assert!(matches!(hello.body, Some(Body::Envelope(_))));
        let frames = [
            Kind::Begin(FileBegin {
                transfer_id: "one".into(),
                relative_path: "work.txt".into(),
                size: 3,
            }),
            Kind::Chunk(FileChunk {
                offset: 0,
                data: b"abc".to_vec(),
            }),
            Kind::End(FileEnd {
                sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            }),
        ];
        for (index, kind) in frames.into_iter().enumerate() {
            let seq = index as u64 + 1;
            teasup_ipc::send_frame(
                &mut client,
                &IpcFrame {
                    seq,
                    body: Some(Body::File(FileFrame { kind: Some(kind) })),
                },
            )
            .await
            .unwrap();
            let reply = teasup_ipc::recv_frame(&mut client).await.unwrap();
            assert_eq!(reply.seq, seq);
            assert!(
                matches!(reply.body, Some(Body::Envelope(e)) if matches!(e.body, Some(envelope::Body::Response(ref r)) if r.code == 0))
            );
        }
        task.await.unwrap().unwrap();
        assert_eq!(std::fs::read(root.join("work.txt")).unwrap(), b"abc");
        std::fs::remove_file(root.join("work.txt")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[tokio::test]
    async fn file_frames_reach_user_helper_through_quic_and_ipc() {
        use prost::Message;
        let root = std::env::temp_dir().join(format!("teasup-e2e-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let (mut pipe, helper) = tokio::io::duplex(8192);
        let helper_root = root.clone();
        let worker = tokio::spawn(async move {
            let cfg = crate::WorkerConfig {
                session_id: 1,
                pipe: String::new(),
                token: "token".into(),
            };
            serve_at_root(helper, &cfg, &helper_root).await
        });
        teasup_ipc::recv_frame(&mut pipe).await.unwrap();
        let server_tls = teasup_transport::tls_identity(&teasup_crypto::Identity::generate()).unwrap();
        let client_tls = teasup_transport::tls_identity(&teasup_crypto::Identity::generate()).unwrap();
        let server = teasup_transport::server_endpoint(
            "127.0.0.1:0".parse().unwrap(),
            &server_tls,
            &client_tls.cert_der,
        )
        .unwrap();
        let address = server.local_addr().unwrap();
        let relay = tokio::spawn(async move {
            let conn = server.accept().await.unwrap().await.unwrap();
            let (mut send, mut recv) = conn.accept_bi().await.unwrap();
            teasup_service::files::relay(&mut recv, &mut send, &mut pipe)
                .await
                .unwrap();
            send.finish().unwrap();
            let _ = send.stopped().await;
        });
        let client = teasup_transport::client_endpoint(&client_tls, &server_tls.cert_der).unwrap();
        let conn = teasup_transport::connect(&client, address).await.unwrap();
        let (mut send, mut recv) = conn.open_bi().await.unwrap();
        let frames = [
            Kind::Begin(FileBegin {
                transfer_id: "one".into(),
                relative_path: "work.txt".into(),
                size: 3,
            }),
            Kind::Chunk(FileChunk {
                offset: 0,
                data: b"abc".to_vec(),
            }),
            Kind::End(FileEnd {
                sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            }),
        ];
        for kind in frames {
            teasup_transport::file_transfer::send(&mut send, &FileFrame { kind: Some(kind) })
                .await
                .unwrap();
            let bytes = teasup_transport::framing::read_frame(&mut recv, teasup_common::limits::CONTROL_MAX)
                .await
                .unwrap();
            let reply = teasup_protocol::Envelope::decode(bytes.as_slice()).unwrap();
            assert!(matches!(reply.body, Some(envelope::Body::Response(r)) if r.code == 0));
        }
        send.finish().unwrap();
        relay.await.unwrap();
        worker.await.unwrap().unwrap();
        assert_eq!(std::fs::read(root.join("work.txt")).unwrap(), b"abc");
        std::fs::remove_file(root.join("work.txt")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
