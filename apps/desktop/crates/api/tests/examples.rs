//! Reads the example answers the server's own tests keep up to date. When one of these fails,
//! the server changed something this app relies on.

use lms_api::{
    AlbumPage, Candidate, ConnectedApp, FilmPage, FolderPage, Health, Invite, KeyApp, Library,
    LibraryDetails, LibraryKind, Me, MyAccount, NewKey, NextEpisode, Outside, Person, Service,
    ServiceKind, ServicePage, ServiceStatus, Settings, ShowPage, TitleKind, TmdbKey, UnnamedFile,
    WatchingItem, WayIn,
};
use serde::de::DeserializeOwned;
use std::{fs, path::Path};

fn example<T: DeserializeOwned>(name: &str) -> T {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../server/test/desktop-examples");
    let text = fs::read_to_string(folder.join(format!("{name}.json"))).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"))
}

#[test]
fn reads_who_is_there() {
    assert!(example::<Health>("health").oldest_desktop_app.is_some());
    assert!(example::<Me>("me").is_owner());
}

#[test]
fn reads_the_library() {
    let library: Library = example("library");
    let film = &library.films[0];
    assert_eq!(
        (film.name.as_str(), film.year),
        ("The Long Harbour", Some(2019))
    );
    assert_eq!(film.quality.as_deref(), Some("2160p HDR10"));
    assert_eq!(
        (
            library.shows[0].episodes.held,
            library.shows[0].episodes.aired
        ),
        (3, 5)
    );
    assert_eq!(library.albums[0].format.as_deref(), Some("FLAC 24/96"));
    assert!(library.albums[0].cover.is_some());
    assert_eq!(library.videos[0].film.name, "Garden party");
    assert!(library.videos[0].picture.is_some());
}

#[test]
fn reads_what_is_being_watched() {
    let watching: Vec<WatchingItem> = example("watching");
    assert_eq!(watching[0].kind, TitleKind::Film);
    assert!(!watching[0].is_video);
    assert_eq!(watching[0].progress.unwrap().position_sec, 600.0);
    assert_eq!(watching[1].episode.as_ref().unwrap().number, 4);
    assert!(watching.iter().all(|item| item.file_id.is_some()));
}

#[test]
fn reads_files_without_a_name() {
    let files: Vec<UnnamedFile> = example("unnamed");
    let [unknown, episode] = &files[..] else {
        panic!("there should be two files");
    };
    assert_eq!(unknown.library.kind, LibraryKind::Shows);
    assert_eq!(unknown.guess.as_ref().unwrap().imdb_id, None);
    let guess = episode.guess.as_ref().unwrap();
    assert_eq!(guess.imdb_id.as_deref(), Some("tt1000002"));
    assert_eq!(guess.episode, None);

    let candidates: Vec<Candidate> = example("candidates");
    assert_eq!(candidates[0].name, "The Long Harbour");
    assert!(candidates[0].picture.is_some());
}

#[test]
fn reads_the_pages() {
    let film: FilmPage = example("film");
    assert!(film.files[0].folder.is_some() && film.find_as.is_none());
    let video: FilmPage = example("video");
    assert_eq!(video.find_as.unwrap().kind, TitleKind::Film);
    let show: ShowPage = example("show");
    assert_eq!(
        show.next,
        Some(NextEpisode {
            season: 1,
            episode: 4
        })
    );
    let [held, missing, ..] = &show.seasons[0].episodes[..] else {
        panic!("the season has too few episodes");
    };
    assert!(held.held && held.file_id.is_some());
    assert!(!missing.held && missing.file_id.is_none());
    let album: AlbumPage = example("album");
    assert_eq!(
        album.discs[1].tracks[0].artist.as_deref(),
        Some("Ash Grove")
    );
}

#[test]
fn reads_libraries_and_folders() {
    let libraries: Vec<LibraryDetails> = example("libraries");
    assert_eq!(libraries.len(), 5);
    assert_eq!(libraries[0].kind, LibraryKind::Movies);
    let bytes = libraries[0].bytes_by_kind.unwrap();
    assert_eq!((bytes.movies, bytes.shows), (5000, 0));
    assert!(libraries[0].last_scan_at.is_some() && libraries[0].scan.is_none());
    let page: FolderPage = example("folders");
    let films = page.folders.iter().find(|folder| folder.name == "films");
    assert_eq!(
        films.unwrap().owners.library.as_ref().unwrap().name,
        "Films"
    );
}

#[test]
fn reads_people_and_their_apps() {
    let people: Vec<Person> = example("people");
    let tomas = people.iter().find(|person| person.name == "Tomas").unwrap();
    assert_eq!(tomas.library_ids.len(), 1);
    assert!(!tomas.password_set && tomas.invite_expires_at.is_some());
    assert_eq!(example::<Invite>("invite").token, "example-token");

    let apps: Vec<ConnectedApp> = example("connected-apps");
    assert_eq!(
        (apps[0].app, apps[0].user.name.as_str()),
        (KeyApp::Halo, "Tomas")
    );
    assert_eq!(example::<NewKey>("new-key").key, "lms_example");
    assert!(example::<MyAccount>("my-account").keys.is_empty());
}

#[test]
fn reads_add_ons() {
    let services: Vec<Service> = example("add-ons");
    let [video, music] = &services[..] else {
        panic!("there should be two add-ons");
    };
    assert_eq!(video.status, ServiceStatus::Online);
    assert_eq!(
        video.addon.as_ref().unwrap().catalogs[0].name,
        "New arrivals"
    );
    assert_eq!(music.kind, ServiceKind::Provider);
    assert!(!music.addon.as_ref().unwrap().abilities.is_empty());
    let page: ServicePage = example("add-on");
    assert!(page.configure_url.is_some());
}

#[test]
fn reads_outside_access_and_settings() {
    let outside: Outside = example("outside");
    assert_eq!(
        (outside.mode, outside.tunnel.token_set),
        (WayIn::Off, false)
    );
    let settings: Settings = example("settings");
    assert_eq!(settings.tmdb_key, TmdbKey::None);
    assert!(settings.watch_folders);
}
