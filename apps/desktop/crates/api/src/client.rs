use crate::{
    APP_VERSION, AlbumPage, Candidate, Error, FilmPage, Health, Library, Me, ServerAddress,
    ShowPage, TitleKind, UnnamedFile, WatchingItem,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;
use std::{fmt, sync::Arc, time::Duration};
use ureq::{
    Agent, Body,
    http::{Response, StatusCode, header},
    tls::{RootCerts, TlsConfig},
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const LARGEST_ANSWER: u64 = 64 * 1024 * 1024;
const LARGEST_PICTURE: u64 = 16 * 1024 * 1024;
const SESSION_COOKIE: &str = "lms_session";
/// Pictures of the library, and of titles to choose from.
const PICTURE_PATHS: [&str; 2] = ["/api/library/pictures/", "/api/metadata/posters/"];

/// The secret behind a sign-in. Kept out of logs by printing nothing of it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// A token as it was stored. `None` when it holds anything a cookie can't.
    pub fn from_stored(text: &str) -> Option<Self> {
        let is_plain = |c: char| c.is_ascii_alphanumeric() || "-_.~".contains(c);
        (!text.is_empty() && text.chars().all(is_plain)).then(|| Self(text.to_owned()))
    }

    /// The secret itself, only for storing it.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Token(hidden)")
    }
}

#[derive(Clone, Debug)]
pub struct SignedIn {
    pub me: Me,
    pub token: Token,
}

/// The title a file is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileName {
    pub imdb_id: String,
    /// For a file of a show.
    pub episode: Option<EpisodeNumber>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EpisodeNumber {
    pub season: u32,
    pub episode: u32,
}

/// An answer that may be the one already held.
#[derive(Clone, Debug, PartialEq)]
pub enum Fresh<T> {
    Same,
    New { answer: T, tag: Option<String> },
}

/// A request that changes something and says how in its body.
#[derive(Clone, Copy)]
pub(crate) enum Method {
    Post,
    Put,
    Patch,
}

/// One server, and optionally the person signed in to it. Requests wait for their answer, so
/// make them away from the interface thread. Copies share their connections.
#[derive(Clone)]
pub struct Client {
    agent: Agent,
    address: Arc<ServerAddress>,
    token: Option<Token>,
}

impl Client {
    /// `pc_name` tells the owner which PC a sign-in is from.
    pub fn new(address: ServerAddress, pc_name: &str) -> Self {
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .user_agent(user_agent(pc_name))
            .tls_config(tls)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_global(Some(REQUEST_TIMEOUT))
            .http_status_as_error(false)
            // The sign-in goes to this address and no other.
            .max_redirects(0)
            .build();
        Self {
            agent: config.into(),
            address: Arc::new(address),
            token: None,
        }
    }

    pub fn with_token(&self, token: Token) -> Self {
        Self {
            token: Some(token),
            ..self.clone()
        }
    }

    pub fn address(&self) -> &ServerAddress {
        &self.address
    }

    pub fn health(&self) -> Result<Health, Error> {
        let answer = self.get("/health", None)?;
        let health: Health = read_json(answer).map_err(|_| Error::NotAServer)?;
        if health.ok {
            Ok(health)
        } else {
            Err(Error::NotAServer)
        }
    }

    /// Whether the server has an owner yet.
    pub fn is_set_up(&self) -> Result<bool, Error> {
        #[derive(Deserialize)]
        struct Setup {
            claimed: bool,
        }
        read_json::<Setup>(self.get("/api/setup", None)?).map(|setup| setup.claimed)
    }

    pub fn sign_in(&self, name: &str, password: &str) -> Result<SignedIn, Error> {
        self.start_session(
            "/api/auth/login",
            json!({ "name": name, "password": password }),
        )
    }

    /// Makes `name` the owner of a new server, with the code from its log.
    pub fn set_up(&self, code: &str, name: &str, password: &str) -> Result<SignedIn, Error> {
        let body = json!({ "code": code, "name": name, "password": password });
        self.start_session("/api/setup/claim", body)
    }

    pub fn me(&self) -> Result<Me, Error> {
        read_json(self.get("/api/auth/me", None)?)
    }

    pub fn sign_out(&self) -> Result<(), Error> {
        self.post("/api/auth/logout", json!({})).map(drop)
    }

    /// Everything to show, sort and search. `tag` is the one of the answer already held.
    pub fn library(&self, tag: Option<&str>) -> Result<Fresh<Library>, Error> {
        self.get_fresh("/api/library", tag)
    }

    pub fn watching(&self, tag: Option<&str>) -> Result<Fresh<Vec<WatchingItem>>, Error> {
        self.get_fresh("/api/library/watching", tag)
    }

    pub fn film(&self, id: &str) -> Result<FilmPage, Error> {
        self.page("films", id)
    }

    pub fn show(&self, id: &str) -> Result<ShowPage, Error> {
        self.page("shows", id)
    }

    pub fn album(&self, id: &str) -> Result<AlbumPage, Error> {
        self.page("albums", id)
    }

    /// The files that need a name. For the owner only, as is everything about naming.
    pub fn unnamed(&self) -> Result<Vec<UnnamedFile>, Error> {
        read_json(self.get("/api/attention", None)?)
    }

    /// Titles of the catalogue that `words` may mean.
    pub fn candidates(&self, kind: TitleKind, words: &str) -> Result<Vec<Candidate>, Error> {
        let kind = match kind {
            TitleKind::Film => "movie",
            TitleKind::Show => "show",
        };
        let words = percent_encoded(words.bytes());
        read_json(self.get(&format!("/api/metadata/search?type={kind}&q={words}"), None)?)
    }

    /// Tells which title a file is. All files the server took for the same title follow.
    pub fn name_file(&self, id: &str, name: &FileName) -> Result<(), Error> {
        let mut body = json!({ "imdbId": name.imdb_id });
        if let Some(EpisodeNumber { season, episode }) = name.episode {
            body["season"] = season.into();
            body["episode"] = episode.into();
        }
        self.change_file(id, "match", body)
    }

    /// Leaves a file out of the library. The file itself stays where it is.
    pub fn ignore_file(&self, id: &str) -> Result<(), Error> {
        self.change_file(id, "ignore", json!({}))
    }

    /// The bytes of a picture an answer named. Addresses that lead anywhere else are refused.
    pub fn picture(&self, path: &str) -> Result<Vec<u8>, Error> {
        let is_picture = PICTURE_PATHS.iter().any(|start| path.starts_with(start));
        if !is_picture || path.contains("..") {
            return Err(Error::Unreadable);
        }
        let mut answer = self.get(path, None)?;
        let read = answer
            .body_mut()
            .with_config()
            .limit(LARGEST_PICTURE)
            .read_to_vec();
        read.map_err(connection_error)
    }

    fn page<T: DeserializeOwned>(&self, kind: &str, id: &str) -> Result<T, Error> {
        check_id(id)?;
        read_json(self.get(&format!("/api/library/{kind}/{id}"), None)?)
    }

    pub(crate) fn change_file(
        &self,
        id: &str,
        change: &str,
        body: serde_json::Value,
    ) -> Result<(), Error> {
        check_id(id)?;
        self.post(&format!("/api/attention/{id}/{change}"), body)
            .map(drop)
    }

    fn get_fresh<T: DeserializeOwned>(
        &self,
        path: &str,
        tag: Option<&str>,
    ) -> Result<Fresh<T>, Error> {
        let answer = self.get(path, tag)?;
        if answer.status() == StatusCode::NOT_MODIFIED {
            return Ok(Fresh::Same);
        }
        let tag = header_text(&answer, header::ETAG);
        Ok(Fresh::New {
            answer: read_json(answer)?,
            tag,
        })
    }

    pub(crate) fn get(&self, path: &str, tag: Option<&str>) -> Result<Response<Body>, Error> {
        let mut request = self.agent.get(self.address.join(path));
        if let Some(cookie) = self.cookie() {
            request = request.header(header::COOKIE, cookie);
        }
        if let Some(tag) = tag {
            request = request.header(header::IF_NONE_MATCH, tag);
        }
        accepted(request.call().map_err(connection_error)?)
    }

    pub(crate) fn post(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<Response<Body>, Error> {
        self.change(Method::Post, path, body)
    }

    pub(crate) fn delete(&self, path: &str) -> Result<Response<Body>, Error> {
        let mut request = self.agent.delete(self.address.join(path));
        if let Some(cookie) = self.cookie() {
            request = request.header(header::COOKIE, cookie);
        }
        accepted(request.call().map_err(connection_error)?)
    }

    pub(crate) fn change(
        &self,
        method: Method,
        path: &str,
        body: serde_json::Value,
    ) -> Result<Response<Body>, Error> {
        let address = self.address.join(path);
        let request = match method {
            Method::Post => self.agent.post(address),
            Method::Put => self.agent.put(address),
            Method::Patch => self.agent.patch(address),
        };
        let mut request = request.header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = self.cookie() {
            request = request.header(header::COOKIE, cookie);
        }
        accepted(request.send(body.to_string()).map_err(connection_error)?)
    }

    fn cookie(&self) -> Option<String> {
        self.token
            .as_ref()
            .map(|token| format!("{SESSION_COOKIE}={}", token.reveal()))
    }

    fn start_session(&self, path: &str, body: serde_json::Value) -> Result<SignedIn, Error> {
        let answer = self.post(path, body)?;
        let token = session_token(&answer).ok_or(Error::NotAServer)?;
        Ok(SignedIn {
            me: read_json(answer)?,
            token,
        })
    }
}

/// Keeps anything but an id out of an address.
pub(crate) fn check_id(id: &str) -> Result<(), Error> {
    if id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        Ok(())
    } else {
        Err(Error::Unreadable)
    }
}

/// The answer when the server did as asked, else what it said instead.
fn accepted(answer: Response<Body>) -> Result<Response<Body>, Error> {
    let status = answer.status();
    if status.is_success() || status == StatusCode::NOT_MODIFIED {
        return Ok(answer);
    }

    #[derive(Deserialize)]
    struct Refusal {
        code: String,
        message: String,
    }
    let retry_after = header_text(&answer, header::RETRY_AFTER)
        .and_then(|seconds| seconds.parse().ok())
        .map(Duration::from_secs);
    let Ok(Refusal { code, message }) = read_json(answer) else {
        // A proxy answers in its own way while the server behind it is away.
        return Err(if status.is_server_error() {
            Error::Unreachable
        } else {
            Error::NotAServer
        });
    };
    if status == StatusCode::UNAUTHORIZED && code == "signed_out" {
        return Err(Error::SignedOut);
    }
    Err(Error::Refused {
        code,
        message,
        retry_after,
    })
}

pub(crate) fn read_json<T: DeserializeOwned>(mut answer: Response<Body>) -> Result<T, Error> {
    let bytes = answer
        .body_mut()
        .with_config()
        .limit(LARGEST_ANSWER)
        .read_to_vec()
        .map_err(connection_error)?;
    serde_json::from_slice(&bytes).map_err(|_| Error::Unreadable)
}

fn connection_error(error: ureq::Error) -> Error {
    match error {
        ureq::Error::Rustls(_) | ureq::Error::Tls(_) => Error::BadCertificate,
        ureq::Error::Io(error) if is_certificate_error(&error) => Error::BadCertificate,
        ureq::Error::BodyExceedsLimit(_) => Error::Unreadable,
        ureq::Error::Protocol(_) => Error::NotAServer,
        _ => Error::Unreachable,
    }
}

/// A refused certificate can surface while reading, wrapped as an input error.
fn is_certificate_error(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::InvalidData
}

fn session_token(answer: &Response<Body>) -> Option<Token> {
    let cookies = answer.headers().get_all(header::SET_COOKIE);
    cookies.iter().find_map(|cookie| {
        let (name, rest) = cookie.to_str().ok()?.split_once('=')?;
        if name.trim() != SESSION_COOKIE {
            return None;
        }
        Token::from_stored(rest.split(';').next()?)
    })
}

fn header_text(answer: &Response<Body>, name: header::HeaderName) -> Option<String> {
    answer.headers().get(name)?.to_str().ok().map(str::to_owned)
}

/// `LastMediaServerDesktop/0.1.0 (STUDIO-PC)`; the server reads the PC's name out of it.
fn user_agent(pc_name: &str) -> String {
    let name = percent_encoded(pc_name.bytes().take(64));
    let app = format!("LastMediaServerDesktop/{APP_VERSION}");
    if name.is_empty() {
        app
    } else {
        format!("{app} ({name})")
    }
}

pub(crate) fn percent_encoded(text: impl Iterator<Item = u8>) -> String {
    let mut encoded = String::new();
    for byte in text {
        if byte.is_ascii_alphanumeric() || b"-_.".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_pc_in_plain_characters() {
        assert_eq!(
            user_agent("Büro (1)"),
            format!("LastMediaServerDesktop/{APP_VERSION} (B%C3%BCro%20%281%29)")
        );
        assert_eq!(
            user_agent(""),
            format!("LastMediaServerDesktop/{APP_VERSION}")
        );
    }

    #[test]
    fn keeps_what_is_searched_for_in_one_piece() {
        let words = percent_encoded("Fast & Furious? #1".bytes());
        assert_eq!(words, "Fast%20%26%20Furious%3F%20%231");
    }

    #[test]
    fn takes_only_a_token_that_fits_a_cookie() {
        assert!(Token::from_stored("abc-DEF_123").is_some());
        for text in ["", "a;b", "a\r\nb", "a b"] {
            assert_eq!(Token::from_stored(text), None, "{text:?}");
        }
    }

    #[test]
    fn never_prints_a_token() {
        let token = Token::from_stored("verysecret").unwrap();
        assert!(!format!("{token:?}").contains("verysecret"));
    }
}
