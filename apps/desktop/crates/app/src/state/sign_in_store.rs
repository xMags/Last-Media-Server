use gpui_kit::{App, Task, TaskExt};
use lms_api::{ServerAddress, Token};

/// Keeps sign-ins in Windows Credential Manager, one for each server and profile.
#[derive(Clone)]
pub struct SignInStore {
    prefix: String,
}

impl SignInStore {
    pub fn new(profile: Option<&str>) -> Self {
        let prefix = match profile {
            Some(profile) => format!("Last Media Server ({profile})"),
            None => "Last Media Server".into(),
        };
        Self { prefix }
    }

    pub fn read(&self, address: &ServerAddress, cx: &App) -> Task<Option<Token>> {
        let read = cx.read_credentials(&self.key(address));
        cx.spawn(async move |_| {
            // Unreadable is the same as absent: the person signs in again.
            let (_, secret) = read.await.ok().flatten()?;
            Token::from_stored(std::str::from_utf8(&secret).ok()?)
        })
    }

    pub fn write(&self, address: &ServerAddress, name: &str, token: &Token, cx: &App) {
        let write = cx.write_credentials(&self.key(address), name, token.reveal().as_bytes());
        // Without it the person has to sign in at the next start, which needs no message now.
        write.detach_and_log_err(cx);
    }

    pub fn delete(&self, address: &ServerAddress, cx: &App) {
        cx.delete_credentials(&self.key(address))
            .detach_and_log_err(cx);
    }

    fn key(&self, address: &ServerAddress) -> String {
        format!("{}: {address}", self.prefix)
    }
}
