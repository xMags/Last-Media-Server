use crate::{SearchText, words};
use lms_api::{
    AlbumItem, FilmItem, Library, LibraryKind, ShowItem, TitleKind, UnnamedFile, VideoItem,
};

/// Fewer than this and a film page leaves out its row of related films.
const FEWEST_RELATED: usize = 6;

/// One of the parts of the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shelf {
    Films,
    Shows,
    Videos,
    Music,
}

impl Shelf {
    pub const ALL: [Self; 4] = [Self::Films, Self::Shows, Self::Videos, Self::Music];

    /// Where the titles of a library of the server are.
    pub fn of(kind: LibraryKind) -> Self {
        match kind {
            LibraryKind::Movies => Self::Films,
            LibraryKind::Shows => Self::Shows,
            LibraryKind::Videos => Self::Videos,
            LibraryKind::Music => Self::Music,
        }
    }

    /// Where a file will be once it has a name. A library of films may hold episodes too.
    pub fn of_file(file: &UnnamedFile) -> Self {
        let kind = file.guess.as_ref().and_then(|guess| guess.kind);
        if kind == Some(TitleKind::Show) {
            return Self::Shows;
        }
        Self::of(file.library.kind)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Films => "Films",
            Self::Shows => "Shows",
            Self::Videos => "Videos",
            Self::Music => "Music",
        }
    }

    /// What it holds, in the plural: `films`, `shows`, `videos` or `albums`.
    pub fn holds(self) -> &'static str {
        match self {
            Self::Films => "films",
            Self::Shows => "shows",
            Self::Videos => "videos",
            Self::Music => "albums",
        }
    }
}

/// A film, show, video or album as walls and lists show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Title {
    pub id: String,
    pub shelf: Shelf,
    pub name: String,
    pub year: Option<i32>,
    /// Genres, or the artist of an album.
    pub by: String,
    pub genres: Vec<String>,
    pub added_at: String,
    pub size_bytes: u64,
    pub duration_sec: Option<u32>,
    /// Picture quality, or the sound format of an album.
    pub format: Option<String>,
    /// The line under the name.
    pub caption: String,
    pub picture: Option<String>,
    /// The width of a video's picture by its height, where that is known.
    pub aspect: Option<f32>,
    pub(crate) search: SearchText,
    pub(crate) sort_name: SearchText,
}

impl Title {
    pub fn matches(&self, query: &SearchText) -> bool {
        self.search.matches(query)
    }

    fn from_film(film: FilmItem) -> Self {
        let year = film.year.map(|year| year.to_string());
        let caption = words::joined([year, film.quality.clone()]);
        Self::new(
            Shelf::Films,
            film.id,
            film.name,
            film.year,
            film.genres.join(", "),
            caption,
        )
        .with_genres(film.genres)
        .with_details(
            film.added_at,
            film.size_bytes,
            film.duration_sec,
            film.quality,
        )
        .with_picture(film.poster)
    }

    fn from_video(video: VideoItem) -> Self {
        let VideoItem {
            film,
            picture,
            aspect,
        } = video;
        let length = film.duration_sec.map(words::clip_length);
        let caption = words::joined([length, film.quality.clone()]);
        let title = Self::new(
            Shelf::Videos,
            film.id,
            film.name,
            None,
            String::new(),
            caption,
        )
        .with_genres(Vec::new())
        .with_details(
            film.added_at,
            film.size_bytes,
            film.duration_sec,
            film.quality,
        )
        .with_picture(picture);
        Self { aspect, ..title }
    }

    fn from_show(show: ShowItem) -> Self {
        let caption = words::episode_count(show.episodes);
        Self::new(
            Shelf::Shows,
            show.id,
            show.name,
            show.year,
            show.genres.join(", "),
            caption,
        )
        .with_genres(show.genres)
        .with_details(
            show.added_at,
            show.size_bytes,
            show.duration_sec,
            show.quality,
        )
        .with_picture(show.poster)
    }

    fn from_album(album: AlbumItem) -> Self {
        let genres = album.genre.into_iter().collect();
        let caption = album.artist.clone();
        Self::new(
            Shelf::Music,
            album.id,
            album.name,
            album.year,
            album.artist,
            caption,
        )
        .with_genres(genres)
        .with_details(
            album.added_at,
            album.size_bytes,
            Some(album.duration_sec),
            album.format,
        )
        .with_picture(album.cover)
    }

    fn new(
        shelf: Shelf,
        id: String,
        name: String,
        year: Option<i32>,
        by: String,
        caption: String,
    ) -> Self {
        let sort_name = SearchText::new(&with_even_numbers(without_article(&name)));
        Self {
            id,
            shelf,
            name,
            year,
            by,
            genres: Vec::new(),
            added_at: String::new(),
            size_bytes: 0,
            duration_sec: None,
            format: None,
            caption,
            picture: None,
            aspect: None,
            search: SearchText::default(),
            sort_name,
        }
    }

    fn with_genres(mut self, genres: Vec<String>) -> Self {
        let year = self.year.map(|year| year.to_string()).unwrap_or_default();
        let text = format!("{} {year} {} {}", self.name, self.by, genres.join(" "));
        self.search = SearchText::new(&text);
        self.genres = genres;
        self
    }

    fn with_details(
        mut self,
        added_at: String,
        size_bytes: u64,
        duration_sec: Option<u32>,
        format: Option<String>,
    ) -> Self {
        self.added_at = added_at;
        self.size_bytes = size_bytes;
        self.duration_sec = duration_sec;
        self.format = format;
        self
    }

    fn with_picture(mut self, picture: Option<String>) -> Self {
        self.picture = picture;
        self
    }
}

/// The whole library, split the way the app shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shelves {
    pub films: Vec<Title>,
    pub shows: Vec<Title>,
    pub videos: Vec<Title>,
    pub albums: Vec<Title>,
}

impl Shelves {
    pub fn new(library: Library) -> Self {
        Self {
            films: library.films.into_iter().map(Title::from_film).collect(),
            shows: library.shows.into_iter().map(Title::from_show).collect(),
            videos: library.videos.into_iter().map(Title::from_video).collect(),
            albums: library.albums.into_iter().map(Title::from_album).collect(),
        }
    }

    pub fn on(&self, shelf: Shelf) -> &[Title] {
        match shelf {
            Shelf::Films => &self.films,
            Shelf::Shows => &self.shows,
            Shelf::Videos => &self.videos,
            Shelf::Music => &self.albums,
        }
    }

    pub fn find(&self, shelf: Shelf, id: &str) -> Option<&Title> {
        self.on(shelf).iter().find(|title| title.id == id)
    }

    /// A title wherever it is. A video moves to another shelf once it is known what it is.
    pub fn find_anywhere(&self, id: &str) -> Option<&Title> {
        Shelf::ALL.iter().find_map(|shelf| self.find(*shelf, id))
    }

    /// How many titles match, for the number beside each tab.
    pub fn count_matches(&self, shelf: Shelf, query: &SearchText) -> usize {
        self.on(shelf)
            .iter()
            .filter(|title| title.matches(query))
            .count()
    }
}

/// The genre of `film` that most other films share, with those films, when there are enough.
pub fn more_in_genre<'a>(films: &'a [Title], film: &Title) -> Option<(String, Vec<&'a Title>)> {
    let others_in = |genre: &str| -> Vec<&'a Title> {
        let shares = |other: &&Title| {
            other.id != film.id && other.genres.iter().any(|other_genre| other_genre == genre)
        };
        films.iter().filter(shares).collect()
    };
    let related = film
        .genres
        .iter()
        .map(|genre| (genre.clone(), others_in(genre)));
    related
        .max_by_key(|(_, others)| others.len())
        .filter(|(_, others)| others.len() >= FEWEST_RELATED)
}

/// `The General` is looked for under G.
fn without_article(name: &str) -> &str {
    for article in ["The ", "A ", "An "] {
        let start = name.get(..article.len());
        if start.is_some_and(|start| start.eq_ignore_ascii_case(article)) {
            return name[article.len()..].trim_start();
        }
    }
    name
}

/// Fills numbers up with zeros, so that part 10 comes after part 2.
fn with_even_numbers(name: &str) -> String {
    const DIGITS: usize = 6;
    let mut even = String::with_capacity(name.len() + DIGITS);
    let mut rest = name;
    while let Some(start) = rest.find(|letter: char| letter.is_ascii_digit()) {
        let (before, from_number) = rest.split_at(start);
        let end = from_number.find(|letter: char| !letter.is_ascii_digit());
        let (number, after) = from_number.split_at(end.unwrap_or(from_number.len()));
        even.push_str(before);
        even.push_str(&format!("{number:0>DIGITS$}"));
        rest = after;
    }
    even + rest
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn puts_part_ten_after_part_two() {
        let sort_name = |name| film(name, None, &[]).sort_name;
        assert!(sort_name("Fantômas 2") < sort_name("Fantômas 10"));
        assert!(sort_name("Fantômas") < sort_name("Fantômas 2: Juve"));
        assert!(sort_name("The 39 Steps") < sort_name("100 Men"));
    }

    pub(crate) fn film(name: &str, year: Option<i32>, genres: &[&str]) -> Title {
        Title::from_film(FilmItem {
            id: name.to_owned(),
            library_id: "library".into(),
            name: name.to_owned(),
            year,
            genres: genres.iter().map(|genre| genre.to_string()).collect(),
            added_at: "2026-01-01T00:00:00.000Z".into(),
            size_bytes: 1_000_000_000,
            duration_sec: Some(5400),
            quality: Some("1080p".into()),
            poster: None,
        })
    }

    #[test]
    fn captions_leave_out_what_is_unknown() {
        assert_eq!(film("Wings", Some(1927), &[]).caption, "1927 · 1080p");
        assert_eq!(film("Wings", None, &[]).caption, "1080p");
    }

    #[test]
    fn shows_a_video_with_its_length_and_wide_picture() {
        let film = FilmItem {
            id: "clip".into(),
            library_id: "library".into(),
            name: "Rain on the roof".into(),
            year: None,
            genres: Vec::new(),
            added_at: "2026-01-01T00:00:00.000Z".into(),
            size_bytes: 1_000_000,
            duration_sec: Some(42),
            quality: Some("2160p".into()),
            poster: Some("/tall.jpg".into()),
        };
        let picture = Some("/wide.jpg".to_owned());
        let video = Title::from_video(VideoItem {
            film,
            picture,
            aspect: Some(0.563),
        });
        assert_eq!(video.aspect, Some(0.563));
        assert_eq!(video.caption, "0:42 · 2160p");
        assert_eq!(video.picture.as_deref(), Some("/wide.jpg"));
        assert!(video.matches(&SearchText::new("rain")));
    }

    #[test]
    fn is_found_by_name_year_and_genre() {
        let wings = film("Wings", Some(1927), &["War", "Romance"]);
        for query in ["wing", "1927", "romance wings"] {
            assert!(wings.matches(&SearchText::new(query)), "{query}");
        }
        assert!(!wings.matches(&SearchText::new("comedy")));
    }

    #[test]
    fn leaves_the_article_out_of_the_order_only() {
        assert_eq!(without_article("The General"), "General");
        assert_eq!(without_article("Theodora"), "Theodora");
        assert_eq!(without_article("Ärger"), "Ärger");
    }

    #[test]
    fn suggests_the_genre_shared_most() {
        let mut films: Vec<_> = (0..7)
            .map(|n| film(&format!("Drama {n}"), None, &["Drama"]))
            .collect();
        films.push(film("Wings", None, &["War", "Drama"]));
        let (genre, others) = more_in_genre(&films, &films[7]).unwrap();
        assert_eq!((genre.as_str(), others.len()), ("Drama", 7));
        assert!(more_in_genre(&films[2..], &films[7]).is_none());
    }
}
