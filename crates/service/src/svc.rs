//! Windows service entry (Session 0, LocalSystem) for TeaSup.
//!
//! Enabled by the `service` feature; a normal `--foreground` run is also possible.

#[cfg(all(windows, feature = "service"))]
pub mod windows_service_impl {
    use crate::{run_scm, ServiceConfig};
    use std::ffi::OsString;
    use std::time::Duration;
    use windows_service::service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
    };
    use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
    use windows_service::service_dispatcher;

    const SERVICE_NAME: &str = "TeaSupService";
    const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

    fn run_service(cfg: ServiceConfig) -> windows_service::Result<()> {
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::mpsc::unbounded_channel();
        let event_handler = move |control_event| -> ServiceControlHandlerResult {
            match control_event {
                ServiceControl::Stop | ServiceControl::Shutdown => {
                    let _ = shutdown_tx.send(());
                    ServiceControlHandlerResult::NoError
                }
                ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
                _ => ServiceControlHandlerResult::NotImplemented,
            }
        };
        let status_handle = service_control_handler::register(SERVICE_NAME, event_handler)?;

        status_handle.set_service_status(ServiceStatus {
            service_type: SERVICE_TYPE,
            current_state: ServiceState::StartPending,
            controls_accepted: ServiceControlAccept::empty(),
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: 0,
            wait_hint: Duration::from_secs(10),
            process_id: None,
        })?;

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
        let mut handle = rt.spawn(run_scm(cfg, ready_tx));
        let code = rt.block_on(async {
            tokio::select! {
                ready = ready_rx => {
                    if ready.is_err() {
                        tracing::error!("service failed during startup: {:?}", handle.await);
                        return 1;
                    }
                    if status_handle.set_service_status(ServiceStatus {
                        service_type: SERVICE_TYPE,
                        current_state: ServiceState::Running,
                        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
                        exit_code: ServiceExitCode::Win32(0),
                        checkpoint: 0,
                        wait_hint: Duration::from_secs(0),
                        process_id: None,
                    }).is_err() { handle.abort(); return 1; }
                    tokio::select! {
                        _ = shutdown_rx.recv() => { handle.abort(); 0 }
                        result = &mut handle => {
                            match result {
                                Ok(Ok(())) => 0,
                                other => { tracing::error!("service stopped unexpectedly: {other:?}"); 1 }
                            }
                        }
                    }
                }
                _ = shutdown_rx.recv() => { handle.abort(); 0 }
            }
        });

        status_handle.set_service_status(ServiceStatus {
            service_type: SERVICE_TYPE,
            current_state: ServiceState::Stopped,
            controls_accepted: ServiceControlAccept::empty(),
            exit_code: ServiceExitCode::Win32(code),
            checkpoint: 0,
            wait_hint: Duration::from_secs(0),
            process_id: None,
        })?;
        Ok(())
    }

    windows_service::define_windows_service!(ffi_service_main, service_main);

    fn service_main(_args: Vec<OsString>) {
        let keys_dir = std::env::var_os("ProgramData")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\ProgramData"))
            .join("TeaSup")
            .join("keys");
        let cfg = ServiceConfig {
            listen: "0.0.0.0:11100".parse().unwrap(),
            keys_dir,
        };
        if let Err(e) = run_service(cfg) {
            eprintln!("service error: {e}");
        }
    }

    /// Entry point used by `main` when the binary is started by SCM.
    pub fn dispatch() -> windows_service::Result<()> {
        service_dispatcher::start(SERVICE_NAME, ffi_service_main)
    }
}
