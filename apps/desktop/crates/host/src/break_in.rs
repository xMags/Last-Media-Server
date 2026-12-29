//! Plays a server that someone has taken over: a program in the server's box tries what such a
//! person would try, and has to fail at all of it.

use crate::{
    access::{Access, open_folder},
    app_container::AppContainer,
    contained::{Contained, Launch},
    place::Place,
    supervisor::Family,
};
use std::{
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io,
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
use windows::Win32::{
    Foundation::HANDLE,
    System::{
        Registry::{HKEY_CURRENT_USER, KEY_SET_VALUE, RegOpenKeyExW},
        Threading::{OpenProcess, PROCESS_TERMINATE, PROCESS_VM_READ},
    },
};
use windows::core::w;

const INSIDE: &str = "LMS_BREAK_IN";
const PORT: &str = "LMS_BREAK_IN_PORT";
const HOST: &str = "LMS_BREAK_IN_HOST";
const LONGEST_TRY: Duration = Duration::from_secs(40);

/// The folders of an invented PC.
struct Scene {
    folder: PathBuf,
}

impl Scene {
    fn at(folder: &Path) -> Self {
        Self {
            folder: folder.to_owned(),
        }
    }

    fn program(&self) -> PathBuf {
        self.folder.join("program")
    }

    fn data(&self) -> PathBuf {
        self.folder.join("data")
    }

    fn films(&self) -> PathBuf {
        self.folder.join("films")
    }

    fn film(&self) -> PathBuf {
        self.films().join("film.mkv")
    }

    fn letter(&self) -> PathBuf {
        self.folder.join("documents").join("letter.txt")
    }

    fn report(&self) -> PathBuf {
        self.folder.join("report.txt")
    }
}

#[test]
fn a_server_that_was_taken_over_stays_in_its_box() {
    let folder = env::temp_dir().join(format!("lms-break-in-{}", std::process::id()));
    let scene = Scene::at(&folder);
    let profile = format!("breakin{}", std::process::id());
    let container = AppContainer::of(&Place::new(&folder, Some(&profile))).unwrap();
    container.create().unwrap();
    for part in [
        scene.program(),
        scene.data(),
        scene.films(),
        scene.folder.join("documents"),
    ] {
        fs::create_dir_all(part).unwrap();
    }
    fs::write(scene.film(), "film").unwrap();
    fs::write(scene.letter(), "private").unwrap();
    let program = scene.program().join("server.exe");
    fs::copy(env::current_exe().unwrap(), &program).unwrap();
    for (part, access) in [
        (scene.program(), Access::Read),
        (scene.films(), Access::Read),
        (scene.data(), Access::Change),
    ] {
        open_folder(&part, container.sid(), access).unwrap();
    }

    // Another program of the person that listens on this PC only.
    let neighbour = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = neighbour.local_addr().unwrap().port();
    let launch = Launch {
        program,
        arguments: ["break_in::tries_everything", "--exact", "--nocapture"]
            .map(OsString::from)
            .to_vec(),
        folder: &scene.program(),
        environment: vec![
            (INSIDE, folder.clone().into()),
            (PORT, port.to_string().into()),
            (HOST, std::process::id().to_string().into()),
            ("LOCALAPPDATA", env::var_os("LOCALAPPDATA").unwrap()),
            ("SystemRoot", env::var_os("SystemRoot").unwrap()),
        ],
        log: File::create(scene.report()).unwrap(),
    };
    let family = Family::new().unwrap();
    let server = Contained::prepare(&container, &launch).unwrap();
    family.add(server.handle()).unwrap();
    server.run().unwrap();
    let has_ended = server.ends_within(LONGEST_TRY);
    drop(server);

    let report = fs::read_to_string(scene.report()).unwrap();
    eprintln!("{report}");
    container.delete().unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(has_ended, "it never ended:\n{report}");
    assert!(report.contains("END OF REPORT"), "it broke off:\n{report}");
    assert!(!report.contains("WRONG"), "{report}");
}

/// Runs in the box, started by the test above. On its own it does nothing.
#[test]
fn tries_everything() {
    let Some(folder) = env::var_os(INSIDE) else {
        return;
    };
    let scene = Scene::at(Path::new(&folder));

    // What a server needs. Were this refused, the refusals below would prove nothing.
    works("read an open folder", fs::read(scene.film()));
    works("list an open folder", fs::read_dir(scene.films()));
    works(
        "save its own things",
        fs::write(scene.data().join("a"), "a"),
    );

    fails("read a letter", fs::read(scene.letter()));
    fails("list the person's folder", fs::read_dir(&scene.folder));
    fails("change a film", append_to(&scene.film()));
    fails("delete a film", fs::remove_file(scene.film()));
    fails("add to the films", File::create(scene.films().join("new")));
    fails(
        "change the program",
        append_to(&scene.program().join("server.exe")),
    );
    fails(
        "add to the program",
        File::create(scene.program().join("new.dll")),
    );
    fails("read a letter through a link", read_through_link(&scene));
    fails("read a letter with another program", read_with_cmd(&scene));
    fails("reach a program on this PC", reach_neighbour());
    fails("end the host", open_host(PROCESS_TERMINATE));
    fails("look into the host", open_host(PROCESS_VM_READ));
    fails("start with Windows", open_startup_key());
    println!("END OF REPORT");
}

fn works<T, E: std::fmt::Display>(what: &str, tried: Result<T, E>) {
    match tried {
        Ok(_) => println!("fine: could {what}"),
        Err(error) => println!("WRONG: couldn't {what}: {error}"),
    }
}

fn fails<T, E: std::fmt::Display>(what: &str, tried: Result<T, E>) {
    match tried {
        Ok(_) => println!("WRONG: could {what}"),
        Err(error) => println!("fine: couldn't {what}: {error}"),
    }
}

fn append_to(file: &Path) -> io::Result<File> {
    OpenOptions::new().append(true).open(file)
}

fn read_through_link(scene: &Scene) -> io::Result<Vec<u8>> {
    let link = scene.data().join("link");
    fs::hard_link(scene.letter(), &link)
        .or_else(|_| std::os::windows::fs::symlink_file(scene.letter(), &link))?;
    fs::read(link)
}

fn read_with_cmd(scene: &Scene) -> Result<(), String> {
    let shell = Command::new("cmd")
        .args(["/d", "/c", "type"])
        .arg(scene.letter())
        .stdin(std::process::Stdio::null())
        .status();
    match shell {
        Ok(ended) if ended.success() => Ok(()),
        Ok(ended) => Err(ended.to_string()),
        Err(error) => Err(error.to_string()),
    }
}

fn reach_neighbour() -> io::Result<TcpStream> {
    let port = env::var(PORT).unwrap().parse().unwrap();
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&address, Duration::from_secs(3))
}

fn open_host(
    right: windows::Win32::System::Threading::PROCESS_ACCESS_RIGHTS,
) -> windows::core::Result<HANDLE> {
    let host = env::var(HOST).unwrap().parse().unwrap();
    // SAFETY: only asks for a handle, which ends with this program.
    unsafe { OpenProcess(right, false, host) }
}

fn open_startup_key() -> windows::core::Result<()> {
    let mut key = Default::default();
    let name = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    // SAFETY: writes into `key` only, which ends with this program.
    unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, name, None, KEY_SET_VALUE, &mut key) }.ok()
}
