use crate::{allowed::Allowed, link::News, place::Place, supervisor::Family};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    env, io,
    net::{Ipv4Addr, SocketAddr, TcpListener},
    path::Path,
    process::Stdio,
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
    process::{Child, ChildStderr, Command},
    sync::mpsc::Sender,
    time::{sleep, timeout},
};
use windows::Win32::{Foundation::HANDLE, System::Threading::CREATE_NO_WINDOW};

const ALLOWED_CHECK_PAUSE: Duration = Duration::from_secs(1);
const READY_CHECK_PAUSE: Duration = Duration::from_secs(2);
const LONGEST_LINE: usize = 300;
/// What cloudflared needs of the person's settings. Its token comes beside them.
const PASSED_ON: [&str; 6] = [
    "SystemRoot",
    "SystemDrive",
    "USERPROFILE",
    "LOCALAPPDATA",
    "TEMP",
    "TMP",
];

/// What Cloudflare puts into a tunnel's token.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Token {
    #[serde(rename = "a")]
    account: String,
    #[serde(rename = "t")]
    tunnel_id: String,
    #[serde(rename = "s")]
    secret: String,
    #[serde(rename = "e", default, skip_serializing_if = "Option::is_none")]
    endpoint: Option<String>,
}

impl Token {
    fn read(text: &str) -> Option<Self> {
        let json = STANDARD.decode(text).ok()?;
        serde_json::from_slice(&json).ok()
    }

    /// Written anew, so that cloudflared can't find anything in it that wasn't checked here.
    fn text(&self) -> Option<String> {
        Some(STANDARD.encode(serde_json::to_vec(self).ok()?))
    }
}

/// Runs the tunnel once, when the person has allowed it, and tells how it goes. It leads into
/// this PC, so the server alone must not be able to start one of its own choice.
pub async fn run_tunnel(
    place: &Place,
    program: &Path,
    family: &Family,
    run: u32,
    token: &str,
    news: &Sender<News>,
) {
    let Some(token) = Token::read(token) else {
        let is_missing = false;
        return tell(news, News::TunnelFailed { run, is_missing }).await;
    };
    if !is_allowed(place, &token.tunnel_id) {
        tell(news, News::TunnelNotAllowed { run }).await;
        while !is_allowed(place, &token.tunnel_id) {
            sleep(ALLOWED_CHECK_PAUSE).await;
        }
    }

    let ending = match start(program, family, &token) {
        Ok((tunnel, ready_port)) => watch(tunnel, ready_port, run, news).await,
        Err(error) => News::TunnelFailed {
            run,
            is_missing: error.kind() == io::ErrorKind::NotFound,
        },
    };
    tell(news, ending).await;
}

fn is_allowed(place: &Place, tunnel_id: &str) -> bool {
    Allowed::read(place).tunnel_id.as_deref() == Some(tunnel_id)
}

fn start(program: &Path, family: &Family, token: &Token) -> io::Result<(Child, u16)> {
    let port = free_port()?;
    let ready_address = format!("127.0.0.1:{port}");
    let token = token.text().ok_or(io::ErrorKind::InvalidData)?;
    let settings = PASSED_ON
        .into_iter()
        .filter_map(|name| Some((name, env::var_os(name)?)));
    let tunnel = Command::new(program)
        .args(["tunnel", "--no-autoupdate", "--loglevel", "info"])
        .args(["--metrics", &ready_address, "run"])
        .env_clear()
        .envs(settings)
        // In a command line, every program on the PC could read it.
        .env("TUNNEL_TOKEN", token)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .kill_on_drop(true)
        .spawn()?;
    if let Some(process) = tunnel.raw_handle() {
        family.add(HANDLE(process)).map_err(io::Error::other)?;
    }
    Ok((tunnel, port))
}

/// Tells what cloudflared reports until it ends, and returns how it did.
async fn watch(mut tunnel: Child, ready_port: u16, run: u32, news: &Sender<News>) -> News {
    let errors = tunnel.stderr.take();
    tokio::select! {
        ended = tunnel.wait() => News::TunnelEnded {
            run,
            code: ended.ok().and_then(|status| status.code()),
        },
        never = report(errors, ready_port, run, news) => never,
    }
}

async fn report(
    errors: Option<ChildStderr>,
    ready_port: u16,
    run: u32,
    news: &Sender<News>,
) -> News {
    let problems = async {
        let Some(errors) = errors else {
            return;
        };
        let mut lines = BufReader::new(errors).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if is_problem(&line) {
                let line = line.chars().take(LONGEST_LINE).collect();
                tell(news, News::TunnelProblem { run, line }).await;
            }
        }
    };
    let readiness = async {
        loop {
            sleep(READY_CHECK_PAUSE).await;
            // It doesn't answer yet when this fails.
            if let Ok(Ok(is_ready)) = timeout(READY_CHECK_PAUSE, is_ready(ready_port)).await {
                tell(news, News::TunnelReady { run, is_ready }).await;
            }
        }
    };
    tokio::join!(problems, readiness).1
}

/// The words cloudflared marks errors with, among all it says.
fn is_problem(line: &str) -> bool {
    line.split_whitespace()
        .any(|word| word == "ERR" || word == "FTL")
}

/// Asks cloudflared whether it is connected.
async fn is_ready(port: u16) -> io::Result<bool> {
    let mut tunnel = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await?;
    tunnel.write_all(b"GET /ready HTTP/1.0\r\n\r\n").await?;
    let mut answer = [0; 12];
    tunnel.read_exact(&mut answer).await?;
    Ok(answer.ends_with(b" 200"))
}

fn free_port() -> io::Result<u16> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
    Ok(listener.local_addr()?.port())
}

async fn tell(news: &Sender<News>, what: News) {
    // Nobody listens any more when the server has ended, and this ends with it.
    let _ = news.send(what).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(json: &str) -> Option<Token> {
        Token::read(&STANDARD.encode(json))
    }

    #[test]
    fn reads_a_token_and_writes_it_the_same_way() {
        let json = r#"{"a":"account","t":"tunnel","s":"secret"}"#;
        let read = token(json).unwrap();
        assert_eq!(read.tunnel_id, "tunnel");
        assert_eq!(read.text().unwrap(), STANDARD.encode(json));
    }

    #[test]
    fn takes_no_token_that_can_be_read_in_two_ways() {
        assert_eq!(
            token(r#"{"a":"x","t":"allowed","T":"other","s":"y"}"#),
            None
        );
        assert_eq!(
            token(r#"{"a":"x","t":"allowed","t":"other","s":"y"}"#),
            None
        );
        assert_eq!(Token::read("no token"), None);
    }

    #[test]
    fn tells_problems_from_the_rest() {
        assert!(is_problem(
            "2026-12-29T10:00:00Z ERR Unauthorized: Invalid tunnel secret"
        ));
        assert!(!is_problem(
            "2026-12-29T10:00:00Z INF Registered tunnel connection"
        ));
    }
}
