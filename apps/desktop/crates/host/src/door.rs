use std::{io, net::SocketAddr, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, copy_buf, split},
    net::{
        TcpListener, TcpStream,
        windows::named_pipe::{ClientOptions, NamedPipeClient},
    },
    select,
    task::JoinSet,
    time::{Instant, sleep},
};
use windows::Win32::Foundation::ERROR_PIPE_BUSY;

/// What the server calls its end, `\\.\pipe\LOCAL\door` from the inside.
pub const PIPE_NAME: &str = "door";
/// The server takes connections one after the other, which takes it well under a millisecond.
const LONGEST_WAIT: Duration = Duration::from_secs(10);
const BUSY_PAUSE: Duration = Duration::from_millis(5);
/// After a connection couldn't be taken, for example because there are too many.
const PROBLEM_PAUSE: Duration = Duration::from_millis(100);
const PIECE_SIZE: usize = 64 * 1024;

/// Passes connections on to the server, as Windows lets nobody on this PC connect into its box.
/// Goes on until it is dropped, and every connection with it.
pub async fn pass_on(listener: TcpListener, pipe: &str) {
    let mut visits = JoinSet::new();
    loop {
        match listener.accept().await {
            Ok((visitor, address)) => {
                let pipe = pipe.to_owned();
                visits.spawn(async move { attend(visitor, address, &pipe).await });
            }
            Err(_) => sleep(PROBLEM_PAUSE).await,
        }
        while visits.try_join_next().is_some() {}
    }
}

/// Ends when either side does. Whoever was cut off sees that by itself, so there is no one to
/// tell about a problem.
async fn attend(mut visitor: TcpStream, address: SocketAddr, pipe: &str) {
    let Ok(mut server) = enter(pipe).await else {
        return;
    };
    // The server believes this line, so it comes before anything the visitor sends.
    let introduction = format!("VISITOR {}\n", address.ip());
    if server.write_all(introduction.as_bytes()).await.is_err() {
        return;
    }
    // Small answers would otherwise wait for more to send along.
    let _ = visitor.set_nodelay(true);
    let (mut from_server, mut to_server) = split(server);
    let (mut from_visitor, mut to_visitor) = visitor.split();
    select! {
        _ = relay(&mut from_visitor, &mut to_server) => {}
        _ = relay(&mut from_server, &mut to_visitor) => {}
    }
}

async fn relay(
    from: &mut (impl AsyncRead + Unpin),
    to: &mut (impl AsyncWrite + Unpin),
) -> io::Result<()> {
    let mut from = BufReader::with_capacity(PIECE_SIZE, from);
    copy_buf(&mut from, to).await?;
    to.shutdown().await
}

/// Opens a connection into the box. The server can't act as this program through it: that is
/// how the pipe is opened unless asked otherwise.
pub async fn enter(pipe: &str) -> io::Result<NamedPipeClient> {
    let started = Instant::now();
    loop {
        match ClientOptions::new().open(pipe) {
            Err(error) if is_busy(&error) && started.elapsed() < LONGEST_WAIT => {
                sleep(BUSY_PAUSE).await;
            }
            opened => return opened,
        }
    }
}

fn is_busy(error: &io::Error) -> bool {
    error.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32)
}
