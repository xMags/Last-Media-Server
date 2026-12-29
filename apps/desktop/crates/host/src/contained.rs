use crate::{
    app_container::{AppContainer, Capabilities},
    signal::Owned,
};
use anyhow::{Context, Result, ensure};
use std::{
    ffi::{OsStr, OsString, c_void},
    fs::File,
    mem::size_of,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle},
    },
    path::{Path, PathBuf},
    time::Duration,
};
use windows::{
    Win32::{
        Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation, WAIT_OBJECT_0},
        Security::{SECURITY_CAPABILITIES, SID_AND_ATTRIBUTES},
        System::{
            Pipes::CreatePipe,
            Threading::{
                CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
                DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess,
                INFINITE, InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
                PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW,
                TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject,
            },
        },
    },
    core::{HSTRING, PWSTR},
};

/// What is started in the box, and with what.
pub struct Launch<'a> {
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
    pub folder: &'a Path,
    /// All the program gets to see. Nothing is passed on from the host's own.
    pub environment: Vec<(&'static str, OsString)>,
    /// Takes both what the program says and its errors.
    pub log: File,
}

/// A program that runs in the box. Ends with this at the latest.
pub struct Contained {
    process: Owned,
    first_thread: Owned,
    input: Option<File>,
}

impl Contained {
    /// Prepares the program. It does nothing before `run`, so that it can be put into a job
    /// first and can't start anything outside of it.
    pub fn prepare(container: &AppContainer, launch: &Launch) -> Result<Self> {
        let capabilities = Capabilities::new()?;
        let mut allowed: Vec<_> = capabilities
            .sids()
            .iter()
            .map(|sid| SID_AND_ATTRIBUTES {
                Sid: *sid,
                Attributes: SE_GROUP_ENABLED,
            })
            .collect();
        let rights = SECURITY_CAPABILITIES {
            AppContainerSid: container.sid(),
            Capabilities: allowed.as_mut_ptr(),
            CapabilityCount: allowed.len() as u32,
            Reserved: 0,
        };

        let (its_input, our_input) = input_pipe().context("making the input of the server")?;
        let log = HANDLE(launch.log.as_raw_handle());
        let passed_on = [HANDLE(its_input.as_raw_handle()), log];
        for handle in passed_on {
            // SAFETY: both handles are open here.
            unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }
                .context("passing on a handle")?;
        }

        let mut attributes = Attributes::new(2).context("preparing the box")?;
        // SAFETY: `rights`, `passed_on` and what they point to live until the program is made.
        unsafe {
            attributes.set(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &rights)?;
            attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &passed_on)?;
        }
        let mut start = STARTUPINFOEXW::default();
        start.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        start.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        start.StartupInfo.hStdInput = passed_on[0];
        start.StartupInfo.hStdOutput = log;
        start.StartupInfo.hStdError = log;
        start.lpAttributeList = attributes.list();

        let mut command = command_line(&launch.program, &launch.arguments)?;
        let environment = environment_block(&launch.environment)?;
        let mut made = PROCESS_INFORMATION::default();
        // SAFETY: every pointer is to something that lives until the end of this function.
        unsafe {
            CreateProcessW(
                &HSTRING::from(launch.program.as_os_str()),
                Some(PWSTR(command.as_mut_ptr())),
                None,
                None,
                true,
                CREATE_SUSPENDED
                    | CREATE_NO_WINDOW
                    | CREATE_UNICODE_ENVIRONMENT
                    | EXTENDED_STARTUPINFO_PRESENT,
                Some(environment.as_ptr().cast()),
                &HSTRING::from(launch.folder),
                &start.StartupInfo,
                &mut made,
            )
        }
        .context("starting the server in its box")?;
        Ok(Self {
            process: Owned::new(made.hProcess),
            first_thread: Owned::new(made.hThread),
            input: Some(our_input),
        })
    }

    pub fn run(&self) -> Result<()> {
        // SAFETY: the thread's handle is open as long as `self`.
        let paused = unsafe { ResumeThread(self.first_thread.handle()) };
        ensure!(paused != u32::MAX, "the server couldn't be let loose");
        Ok(())
    }

    pub fn handle(&self) -> HANDLE {
        self.process.handle()
    }

    pub fn close_input(&mut self) {
        self.input = None;
    }

    /// Whether it ended within `time`.
    pub fn ends_within(&self, time: Duration) -> bool {
        let time = u32::try_from(time.as_millis()).unwrap_or(INFINITE);
        // SAFETY: the handle is open as long as `self`.
        unsafe { WaitForSingleObject(self.handle(), time) == WAIT_OBJECT_0 }
    }

    /// How it ended, in the words of a log. A program that Windows couldn't even start says
    /// nothing itself.
    pub fn outcome(&self) -> String {
        let mut code = 0;
        // SAFETY: as above; the code is written into `code`.
        match unsafe { GetExitCodeProcess(self.handle(), &mut code) } {
            Ok(()) => format!("code {code:#x}"),
            Err(error) => format!("and its code can't be read: {error}"),
        }
    }

    pub fn kill(&self) -> Result<()> {
        // SAFETY: as above.
        unsafe { TerminateProcess(self.handle(), 1) }.context("ending the server")
    }
}

impl Drop for Contained {
    fn drop(&mut self) {
        // Fails when it has ended already, which is what is wanted. One that was never let
        // loose would otherwise wait for ever.
        let _ = self.kill();
    }
}

/// The capability is in force. The crate has this only as a signed number of another module.
const SE_GROUP_ENABLED: u32 = 4;

fn input_pipe() -> Result<(File, File)> {
    let (mut read, mut write) = (HANDLE::default(), HANDLE::default());
    // SAFETY: both handles are written by the call and owned by the files from then on.
    unsafe {
        CreatePipe(&mut read, &mut write, None, 0)?;
        Ok((
            File::from_raw_handle(read.0),
            File::from_raw_handle(write.0),
        ))
    }
}

/// The extra wishes for a new process.
struct Attributes(Vec<usize>);

impl Attributes {
    fn new(count: u32) -> Result<Self> {
        let mut size = 0;
        // SAFETY: asked without a list, it only tells the size, and says so with an error.
        let _ = unsafe { InitializeProcThreadAttributeList(None, count, None, &mut size) };
        let mut list = Self(vec![0; size.div_ceil(size_of::<usize>())]);
        // SAFETY: the list is as large as Windows has just asked for.
        unsafe { InitializeProcThreadAttributeList(Some(list.list()), count, None, &mut size) }?;
        Ok(list)
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        LPPROC_THREAD_ATTRIBUTE_LIST(self.0.as_mut_ptr().cast())
    }

    /// # Safety
    /// `value` must be what `attribute` asks for, and live until the process is made.
    unsafe fn set<T>(&mut self, attribute: u32, value: &T) -> Result<()> {
        let value: *const c_void = (&raw const *value).cast();
        // SAFETY: the list was initialised by `new`; the rest is up to the caller.
        unsafe {
            UpdateProcThreadAttribute(
                self.list(),
                0,
                attribute as usize,
                Some(value),
                size_of::<T>(),
                None,
                None,
            )
        }
        .context("preparing the box")
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        // SAFETY: initialised by `new` and deleted only here.
        unsafe { DeleteProcThreadAttributeList(self.list()) };
    }
}

/// All arguments are file names and options of ours, so quotes around them are enough.
fn command_line(program: &Path, arguments: &[OsString]) -> Result<Vec<u16>> {
    let mut line = Vec::new();
    for part in
        std::iter::once(program.as_os_str()).chain(arguments.iter().map(OsString::as_os_str))
    {
        let letters: Vec<u16> = part.encode_wide().collect();
        let is_plain = !letters.contains(&(b'"' as u16)) && letters.last() != Some(&(b'\\' as u16));
        ensure!(is_plain, "{} can't be passed on", part.display());
        line.extend(wide("\""));
        line.extend(letters);
        line.extend(wide("\" "));
    }
    line.push(0);
    Ok(line)
}

fn environment_block(values: &[(&str, OsString)]) -> Result<Vec<u16>> {
    // Windows wants the names in this order.
    let mut values: Vec<_> = values.iter().collect();
    values.sort_by_key(|(name, _)| name.to_uppercase());
    let mut block = Vec::new();
    for (name, value) in values {
        let value: Vec<u16> = value.encode_wide().collect();
        ensure!(!value.contains(&0), "{name} can't be passed on");
        block.extend(wide(name));
        block.extend(wide("="));
        block.extend(value);
        block.push(0);
    }
    block.push(0);
    Ok(block)
}

fn wide(text: &str) -> impl Iterator<Item = u16> {
    OsStr::new(text)
        .encode_wide()
        .collect::<Vec<_>>()
        .into_iter()
}
