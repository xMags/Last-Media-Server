//! The links that start something in one of the players. They carry only ids: the player finds
//! them on the server it is signed in to.

/// Starts a film in Halo. Without a file, Halo asks which one to play.
pub fn film_link(play_id: &str, file_id: Option<&str>) -> String {
    let link = format!("halo://play/movie/{play_id}");
    with_part(link, '?', "file", file_id)
}

/// Starts an episode in Halo. Its id is the show's, followed by `:season:episode`.
pub fn episode_link(play_id: &str, file_id: Option<&str>) -> String {
    let show_id = play_id.rsplitn(3, ':').last().unwrap_or(play_id);
    let link = format!("halo://play/series/{show_id}?video={play_id}");
    with_part(link, '&', "file", file_id)
}

/// Starts an album in Last Music Player, from its beginning or from one song.
pub fn album_link(album_id: &str, track_id: Option<&str>) -> String {
    let link = format!("lastmusicplayer://play/album/{album_id}");
    with_part(link, '?', "track", track_id)
}

fn with_part(link: String, separator: char, name: &str, value: Option<&str>) -> String {
    match value {
        Some(value) => format!("{link}{separator}{name}={value}"),
        None => link,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_names_its_file() {
        let link = film_link("tt1000001", Some("Example000000009"));
        assert_eq!(link, "halo://play/movie/tt1000001?file=Example000000009");
        assert_eq!(film_link("lms:abc", None), "halo://play/movie/lms:abc");
    }

    #[test]
    fn an_episode_names_its_show() {
        let link = episode_link("tt1000002:1:4", Some("Example000000010"));
        let expected = "halo://play/series/tt1000002?video=tt1000002:1:4&file=Example000000010";
        assert_eq!(link, expected);
        // A show the catalogue doesn't know has an id with a colon of its own.
        let link = episode_link("lms:abc:0:12", None);
        assert_eq!(link, "halo://play/series/lms:abc?video=lms:abc:0:12");
    }

    #[test]
    fn an_album_may_start_with_a_song() {
        let link = album_link("Album1", Some("Song2"));
        assert_eq!(link, "lastmusicplayer://play/album/Album1?track=Song2");
        assert_eq!(
            album_link("Album1", None),
            "lastmusicplayer://play/album/Album1"
        );
    }
}
