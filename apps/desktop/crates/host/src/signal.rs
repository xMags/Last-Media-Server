use crate::place::Place;
use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE},
        System::Threading::{
            CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, OpenMutexW,
            ReleaseMutex, SYNCHRONIZATION_SYNCHRONIZE, SetEvent, WaitForSingleObject,
        },
    },
    core::{HSTRING, Result},
};

/// A Windows object that is closed when it is no longer needed.
pub struct Owned(HANDLE);

// SAFETY: the objects kept here (events, mutexes, jobs) may be used from any thread.
unsafe impl Send for Owned {}
// SAFETY: as above; Windows does the locking.
unsafe impl Sync for Owned {}

impl Owned {
    pub fn new(handle: HANDLE) -> Self {
        Self(handle)
    }

    pub fn handle(&self) -> HANDLE {
        self.0
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: this is the only owner of the handle. Nothing can be done if closing fails.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Held by the host as long as it runs, so that there is only one.
pub struct RunningMark(#[expect(dead_code, reason = "held for its lifetime")] Owned);

impl RunningMark {
    /// Nothing when another host is running already.
    pub fn take(place: &Place) -> Result<Option<Self>> {
        let name = running_name(place);
        // SAFETY: the name outlives the call; the handle is owned from here on.
        let mark = Owned::new(unsafe { CreateMutexW(None, false, &name) }?);
        // SAFETY: reads the calling thread's own error, set by the call above.
        let is_taken = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        Ok((!is_taken).then_some(Self(mark)))
    }

    pub fn exists(place: &Place) -> bool {
        let name = running_name(place);
        // SAFETY: the name outlives the call; the handle is closed at once.
        let found = unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &name) };
        found.map(Owned::new).is_ok()
    }
}

/// Asks the host to stop the server and end, from this process or another one.
pub struct StopSignal(Owned);

impl StopSignal {
    pub fn create(place: &Place) -> Result<Self> {
        let name = stop_name(place);
        // SAFETY: the name outlives the call; the handle is owned from here on.
        let event = unsafe { CreateEventW(None, true, false, &name) }?;
        Ok(Self(Owned::new(event)))
    }

    pub fn give(&self) {
        // SAFETY: the event is open as long as `self`. It can't fail for a valid event.
        let _ = unsafe { SetEvent(self.0.handle()) };
    }

    /// Tells the host of `place`, if there is one.
    pub fn give_to(place: &Place) {
        let name = stop_name(place);
        // SAFETY: the name outlives the call; the handle is owned from here on.
        if let Ok(event) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, &name) } {
            Self(Owned::new(event)).give();
        }
    }

    pub fn handle(&self) -> HANDLE {
        self.0.handle()
    }
}

/// Held while one program changes something that others change too. Belongs to its thread.
pub struct Turn(Owned);

impl Turn {
    pub fn wait_for(place: &Place, thing: &str) -> Result<Self> {
        let name = HSTRING::from(place.object_name(thing));
        // SAFETY: the name outlives the call; the handle is owned from here on. One whose owner
        // crashed is handed on as well, and what it guards is always written whole.
        unsafe {
            let turn = Owned::new(CreateMutexW(None, false, &name)?);
            WaitForSingleObject(turn.handle(), INFINITE);
            Ok(Self(turn))
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        // SAFETY: held by this thread since `wait_for`.
        let _ = unsafe { ReleaseMutex(self.0.handle()) };
    }
}

fn running_name(place: &Place) -> HSTRING {
    HSTRING::from(place.object_name("Host"))
}

fn stop_name(place: &Place) -> HSTRING {
    HSTRING::from(place.object_name("Stop"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn lets_only_one_host_run() {
        let name = format!("test{}", std::process::id());
        let place = Place::new(Path::new("app"), Some(&name));
        assert!(!RunningMark::exists(&place));

        let mark = RunningMark::take(&place).unwrap();
        assert!(mark.is_some());
        assert!(RunningMark::exists(&place));
        assert!(RunningMark::take(&place).unwrap().is_none());

        drop(mark);
        assert!(!RunningMark::exists(&place));
    }
}
