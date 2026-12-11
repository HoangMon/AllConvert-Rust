use allconvert_core::settings::SettingsStore;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const IPC_PORT: u16 = 47921;
const MAX_IPC_BYTES: u64 = 64 * 1024; // 64 KB cap to prevent local OOM DoS

fn ipc_socket_addr() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], IPC_PORT))
}

fn token_file_path() -> PathBuf {
    SettingsStore::app_data_dir().join("ipc.token")
}

fn write_fresh_ipc_token() -> String {
    let token = uuid::Uuid::new_v4().simple().to_string();
    let path = token_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&path, &token);
    token
}

fn read_ipc_token() -> Option<String> {
    let raw = std::fs::read_to_string(token_file_path()).ok()?;
    let trimmed = raw.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcLaunchPayload {
    pub mode: String, // "convert" | "wheel" | "settings" | "show"
    pub preset_name: Option<String>,
    pub files: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct IpcEnvelope {
    token: String,
    payload: IpcLaunchPayload,
}

/// Ensures only ONE AllConvert-Rust instance runs at a time.
/// When Windows Explorer launches N processes for N selected files, instances #2..#N
/// forward their files over authenticated localhost IPC to instance #1 and exit immediately (< 5 ms).
pub struct SingleInstanceGuard {
    incoming: Arc<Mutex<Vec<IpcLaunchPayload>>>,
    repaint_ctx: Arc<Mutex<Option<egui::Context>>>,
}

impl SingleInstanceGuard {
    /// Tries to become the primary instance.
    /// Returns `Ok(guard)` if this process is the primary instance, or `Err(())` if
    /// another instance is already running and `payload` was forwarded to it.
    pub fn acquire_or_forward(payload: &IpcLaunchPayload) -> Result<Self, ()> {
        let addr = ipc_socket_addr();
        // Retry briefly in case two Explorer processes race at the exact same millisecond
        for attempt in 0..8 {
            match TcpListener::bind(addr) {
                Ok(listener) => {
                    let expected_token = write_fresh_ipc_token();
                    let incoming = Arc::new(Mutex::new(Vec::new()));
                    let repaint_ctx: Arc<Mutex<Option<egui::Context>>> =
                        Arc::new(Mutex::new(None));

                    let inc_clone = incoming.clone();
                    let ctx_clone = repaint_ctx.clone();
                    std::thread::spawn(move || {
                        for stream in listener.incoming().flatten() {
                            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                            let mut reader = BufReader::new(stream.take(MAX_IPC_BYTES));
                            let mut line = String::new();
                            if reader.read_line(&mut line).is_ok() {
                                if let Ok(env) = serde_json::from_str::<IpcEnvelope>(line.trim()) {
                                    if env.token != expected_token {
                                        continue;
                                    }
                                    let msg = env.payload;
                                    let should_wake = msg.mode != "startup";
                                    if let Ok(mut q) = inc_clone.lock() {
                                        q.push(msg);
                                    }
                                    if should_wake {
                                        crate::tray::restore_main_window_win32();
                                    }
                                    if let Ok(guard) = ctx_clone.lock() {
                                        if let Some(ctx) = guard.as_ref() {
                                            ctx.request_repaint();
                                        }
                                    }
                                }
                            }
                        }
                    });

                    return Ok(Self {
                        incoming,
                        repaint_ctx,
                    });
                }
                Err(_) => {
                    if Self::forward_to_primary(payload) {
                        return Err(());
                    }
                    if attempt < 7 {
                        std::thread::sleep(Duration::from_millis(40));
                    }
                }
            }
        }

        // Fallback if port is blocked by another unrelated app: run standalone
        Ok(Self {
            incoming: Arc::new(Mutex::new(Vec::new())),
            repaint_ctx: Arc::new(Mutex::new(None)),
        })
    }

    fn forward_to_primary(payload: &IpcLaunchPayload) -> bool {
        let Some(token) = read_ipc_token() else {
            return false;
        };
        if let Ok(mut stream) =
            TcpStream::connect_timeout(&ipc_socket_addr(), Duration::from_millis(400))
        {
            let env = IpcEnvelope {
                token,
                payload: payload.clone(),
            };
            if let Ok(json) = serde_json::to_string(&env) {
                let _ = stream.write_all(json.as_bytes());
                let _ = stream.write_all(b"\n");
                let _ = stream.flush();
                return true;
            }
        }
        false
    }

    pub fn attach_repaint_ctx(&self, ctx: egui::Context) {
        if let Ok(mut guard) = self.repaint_ctx.lock() {
            *guard = Some(ctx);
        }
    }

    pub fn drain_incoming(&self) -> Vec<IpcLaunchPayload> {
        if let Ok(mut q) = self.incoming.lock() {
            std::mem::take(&mut *q)
        } else {
            Vec::new()
        }
    }
}
