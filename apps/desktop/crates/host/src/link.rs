use crate::{allowed, door::enter, place::Place, supervisor::Family, tunnel::run_tunnel};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, ReadHalf, WriteHalf, split},
    net::windows::named_pipe::NamedPipeClient,
    sync::mpsc::{self, Receiver, Sender},
    task::{JoinSet, spawn_blocking},
    time::sleep,
};

const RETRY_PAUSE: Duration = Duration::from_millis(500);
/// Room for the folders of many libraries. A server that says more is cut off.
const LONGEST_REQUEST: u64 = 1024 * 1024;
const ANSWERS_WAITING: usize = 64;

/// What the server in the box may ask of the host. It is checked like anything a stranger
/// says, as the box is there for the day when someone else speaks through the server.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(
    tag = "ask",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
enum Request {
    StartTunnel {
        run: u32,
        token: String,
    },
    StopTunnel,
    /// The folders of all libraries, told at the start and after each change.
    UsedFolders {
        folders: Vec<String>,
    },
    RenewFolder {
        folder: String,
    },
}

/// `run` tells the news of one start of the tunnel from those of the one before.
#[derive(Debug, Serialize)]
#[serde(
    tag = "say",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum News {
    /// The person hasn't allowed this tunnel. It starts as soon as they do.
    TunnelNotAllowed {
        run: u32,
    },
    TunnelProblem {
        run: u32,
        line: String,
    },
    TunnelReady {
        run: u32,
        is_ready: bool,
    },
    TunnelEnded {
        run: u32,
        code: Option<i32>,
    },
    TunnelFailed {
        run: u32,
        is_missing: bool,
    },
    FolderRenewed {
        folder: String,
    },
}

/// Does for the server what it can't do from inside its box.
pub struct Helper {
    pub place: Place,
    pub pipe: String,
    pub tunnel_program: PathBuf,
    pub family: Arc<Family>,
}

impl Helper {
    /// Finds the server again after each of its starts. Goes on until it is dropped, and the
    /// tunnel with it.
    pub async fn help(&self) {
        let mut used = UsedFolders::default();
        loop {
            if let Ok(server) = enter(&self.pipe).await {
                // It ended or said something it shouldn't. Either way it can come back.
                let _ = self.listen(server, &mut used).await;
            }
            sleep(RETRY_PAUSE).await;
        }
    }

    async fn listen(&self, mut server: NamedPipeClient, used: &mut UsedFolders) -> Result<()> {
        server.write_all(b"HOST\n").await?;
        let (requests, answers) = split(server);
        let (news, waiting) = mpsc::channel(ANSWERS_WAITING);
        tokio::select! {
            ended = self.answer_all(requests, &news, used) => ended,
            ended = pass_on(waiting, answers) => ended,
        }
    }

    async fn answer_all(
        &self,
        requests: ReadHalf<NamedPipeClient>,
        news: &Sender<News>,
        used: &mut UsedFolders,
    ) -> Result<()> {
        let mut requests = BufReader::new(requests);
        // Dropped with this function, which ends the tunnel when the server is gone.
        let mut tunnel = JoinSet::new();
        loop {
            let mut line = Vec::new();
            let mut limited = (&mut requests).take(LONGEST_REQUEST);
            limited.read_until(b'\n', &mut line).await?;
            if line.last() != Some(&b'\n') {
                return Ok(());
            }
            let request = serde_json::from_slice(&line)?;
            self.answer(request, news, &mut tunnel, used).await?;
        }
    }

    async fn answer(
        &self,
        request: Request,
        news: &Sender<News>,
        tunnel: &mut JoinSet<()>,
        used: &mut UsedFolders,
    ) -> Result<()> {
        match request {
            Request::StartTunnel { run, token } => {
                tunnel.shutdown().await;
                let (place, program) = (self.place.clone(), self.tunnel_program.clone());
                let (family, news) = (self.family.clone(), news.clone());
                tunnel.spawn(async move {
                    run_tunnel(&place, &program, &family, run, &token, &news).await;
                });
            }
            Request::StopTunnel => tunnel.shutdown().await,
            Request::UsedFolders { folders } => {
                let given_up = used.update(folders);
                let place = self.place.clone();
                spawn_blocking(move || allowed::close_folders(&place, |open| !given_up.has(open)))
                    .await??;
            }
            Request::RenewFolder { folder } => {
                let (place, asked) = (self.place.clone(), folder.clone());
                // The server finds out itself what it still can't read.
                let _ = spawn_blocking(move || allowed::renew_folder(&place, &asked)).await?;
                news.send(News::FolderRenewed { folder }).await?;
            }
        }
        Ok(())
    }
}

async fn pass_on(mut news: Receiver<News>, mut server: WriteHalf<NamedPipeClient>) -> Result<()> {
    while let Some(news) = news.recv().await {
        let mut line = serde_json::to_vec(&news)?;
        line.push(b'\n');
        server.write_all(&line).await?;
    }
    Ok(())
}

/// Remembers which folders the libraries had, as a folder that was just picked in the window
/// belongs to none yet and has to stay open.
#[derive(Default)]
struct UsedFolders(Option<Vec<PathBuf>>);

/// Tells the folders that no library has any more.
struct GivenUp {
    /// Nothing before the first report. What a window left open when it was closed goes then.
    before: Option<Vec<PathBuf>>,
    now: Vec<PathBuf>,
}

impl UsedFolders {
    fn update(&mut self, folders: Vec<String>) -> GivenUp {
        let now: Vec<_> = folders.iter().map(|folder| comparable(folder)).collect();
        GivenUp {
            before: self.0.replace(now.clone()),
            now,
        }
    }
}

impl GivenUp {
    fn has(&self, open: &str) -> bool {
        let open = comparable(open);
        // A library may also be a folder inside of an open one.
        let serves = |used: &Vec<PathBuf>| used.iter().any(|folder| folder.starts_with(&open));
        !serves(&self.now) && self.before.as_ref().is_none_or(serves)
    }
}

/// Windows doesn't tell capitals from small letters in names.
fn comparable(folder: &str) -> PathBuf {
    PathBuf::from(folder.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn closes_only_what_a_library_gave_up() {
        let mut used = UsedFolders::default();
        let first = used.update(folders(&[r"D:\Films", r"D:\Shows"]));
        assert!(first.has(r"D:\Left from last time"));
        assert!(!first.has(r"d:\films"));

        let second = used.update(folders(&[r"D:\Films"]));
        assert!(second.has(r"D:\Shows"));
        assert!(!second.has(r"D:\Just picked"));
        assert!(!second.has(r"D:\Films"));
    }

    #[test]
    fn keeps_a_folder_that_holds_a_library() {
        let mut used = UsedFolders::default();
        let first = used.update(folders(&[r"D:\Media\Films", r"D:\Media\Shows"]));
        assert!(!first.has(r"D:\Media"));
        assert!(!used.update(folders(&[r"D:\Media\Shows"])).has(r"D:\Media"));
        assert!(used.update(folders(&[])).has(r"D:\Media"));
    }

    #[test]
    fn understands_only_what_the_server_may_ask() {
        let read = |text| serde_json::from_str::<Request>(text).ok();
        assert_eq!(
            read(r#"{"ask":"start-tunnel","run":3,"token":"abc"}"#),
            Some(Request::StartTunnel {
                run: 3,
                token: "abc".into()
            })
        );
        assert_eq!(read(r#"{"ask":"open-folder","folder":"C:\\"}"#), None);
    }

    #[test]
    fn says_news_the_way_the_server_reads_it() {
        let text = serde_json::to_string(&News::TunnelReady {
            run: 1,
            is_ready: true,
        });
        assert_eq!(
            text.unwrap(),
            r#"{"say":"tunnel-ready","run":1,"isReady":true}"#
        );
    }
}
