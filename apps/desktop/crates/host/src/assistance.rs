use crate::{door::pass_on, link::Helper};
use anyhow::{Context, Result};
use std::{net::TcpListener, thread::JoinHandle};
use tokio::{runtime, sync::oneshot};

/// The host's work for the server beyond keeping it running: its door and its helper. Both
/// end with this.
pub struct Assistance {
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Assistance {
    pub fn start(listener: TcpListener, helper: Helper) -> Result<Self> {
        listener.set_nonblocking(true)?;
        let runtime = runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .context("preparing the server's door")?;
        let (stop, stopped) = oneshot::channel();
        let thread = std::thread::Builder::new()
            .name("door".to_owned())
            .spawn(move || {
                runtime.block_on(async {
                    let Ok(listener) = tokio::net::TcpListener::from_std(listener) else {
                        return;
                    };
                    tokio::select! {
                        () = pass_on(listener, &helper.pipe) => {}
                        () = helper.help() => {}
                        _ = stopped => {}
                    }
                });
            })?;
        Ok(Self {
            stop: Some(stop),
            thread: Some(thread),
        })
    }
}

impl Drop for Assistance {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            // One that panicked has written so, and there is nothing left to stop.
            let _ = thread.join();
        }
    }
}
