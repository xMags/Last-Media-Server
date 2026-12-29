use crate::{
    contained::Contained,
    signal::{Owned, StopSignal},
};
use anyhow::{Context, Result, anyhow};
use std::{
    mem::size_of,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::{HANDLE, WAIT_OBJECT_0},
    System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
            SetInformationJobObject,
        },
        Threading::{INFINITE, WaitForMultipleObjects, WaitForSingleObject},
    },
};

const FIRST_PAUSE: Duration = Duration::from_secs(2);
const LONGEST_PAUSE: Duration = Duration::from_secs(60);
/// A server that ran this long was fine, so its end is no sign of a lasting problem.
const STEADY_TIME: Duration = Duration::from_secs(120);
/// The server gives itself 5 seconds to finish what it is sending.
const STOP_TIME: Duration = Duration::from_secs(8);

/// Keeps the server running until it is told to stop, and notes each time it ended without. Blocks its thread that long.
pub fn supervise(
    family: &Family,
    prepare: impl Fn() -> Result<Contained>,
    stop: &StopSignal,
    note: impl Fn(anyhow::Error),
) -> Result<()> {
    let mut pause = FIRST_PAUSE;
    loop {
        let started = Instant::now();
        let server = prepare()?;
        family.add(server.handle())?;
        server.run()?;
        if waits_for_stop(&server, stop) {
            return end(server);
        }

        note(anyhow!("the server ended by itself, {}", server.outcome()));
        if started.elapsed() >= STEADY_TIME {
            pause = FIRST_PAUSE;
        }
        if is_given_within(stop, pause) {
            return Ok(());
        }
        pause = longer(pause);
    }
}

/// Waits until the server ends by itself (false) or has to be stopped (true).
fn waits_for_stop(server: &Contained, stop: &StopSignal) -> bool {
    let either = [stop.handle(), server.handle()];
    // SAFETY: both handles stay open while this waits: the caller owns the server and the signal.
    unsafe { WaitForMultipleObjects(&either, false, INFINITE) == WAIT_OBJECT_0 }
}

/// Closes the server's input, which it takes as the request to stop, and waits for it.
fn end(mut server: Contained) -> Result<()> {
    server.close_input();
    if !server.ends_within(STOP_TIME) {
        server.kill()?;
    }
    Ok(())
}

fn is_given_within(stop: &StopSignal, time: Duration) -> bool {
    let time = u32::try_from(time.as_millis()).unwrap_or(INFINITE);
    // SAFETY: the signal is open as long as `stop`.
    unsafe { WaitForSingleObject(stop.handle(), time) == WAIT_OBJECT_0 }
}

fn longer(pause: Duration) -> Duration {
    (pause * 2).min(LONGEST_PAUSE)
}

/// The server, its tunnel and every program they start. Windows ends them all when the host is gone, even
/// if it crashed, so none is left behind holding the port.
pub struct Family(Owned);

impl Family {
    pub fn new() -> windows::core::Result<Self> {
        // SAFETY: a job without a name or special rights; the handle is owned from here on.
        let job = Owned::new(unsafe { CreateJobObjectW(None, None) }?);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `limits` is the structure this kind of information asks for, with its size.
        unsafe {
            SetInformationJobObject(
                job.handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        }?;
        Ok(Self(job))
    }

    pub fn add(&self, process: HANDLE) -> Result<()> {
        // SAFETY: both handles are open: `self` owns the job and the caller the process.
        unsafe { AssignProcessToJobObject(self.0.handle(), process) }
            .context("adding a program to the job of the server")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_longer_after_each_failure_up_to_a_limit() {
        let mut pause = FIRST_PAUSE;
        for _ in 0..10 {
            let next = longer(pause);
            assert!(next >= pause);
            pause = next;
        }
        assert_eq!(pause, LONGEST_PAUSE);
    }
}
