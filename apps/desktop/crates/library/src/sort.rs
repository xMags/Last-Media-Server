use crate::{SearchText, Shelf, Title};
use std::cmp::{Ordering, Reverse};

/// The order of a wall or list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Added,
    Name,
    Year,
    Size,
}

impl Sort {
    pub const ALL: [Self; 4] = [Self::Added, Self::Name, Self::Year, Self::Size];

    /// The orders that mean something on a shelf: a clip has no year.
    pub fn on(shelf: Shelf) -> &'static [Self] {
        match shelf {
            Shelf::Videos => &[Self::Added, Self::Name, Self::Size],
            Shelf::Films | Shelf::Shows | Shelf::Music => &Self::ALL,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Added => "Recently added",
            Self::Name => "Title",
            Self::Year => "Year",
            Self::Size => "Size",
        }
    }

    /// How a choice is written down between starts.
    pub fn key(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Name => "title",
            Self::Year => "year",
            Self::Size => "size",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sort| sort.key() == key)
    }

    pub fn is_descending(self) -> bool {
        matches!(self, Self::Added | Self::Size)
    }

    /// The positions of the titles that match, in this order.
    pub fn arrange(self, titles: &[Title], query: &SearchText) -> Vec<usize> {
        let matches = |index: &usize| titles[*index].matches(query);
        let mut order: Vec<usize> = (0..titles.len()).filter(matches).collect();
        order.sort_by(|&a, &b| self.compare(&titles[a], &titles[b]));
        order
    }

    /// Titles that are equal here follow by name, so the order never depends on the server's.
    fn compare(self, a: &Title, b: &Title) -> Ordering {
        let first = match self {
            Self::Added => b.added_at.cmp(&a.added_at),
            Self::Name => Ordering::Equal,
            // An unknown year goes last.
            Self::Year => (a.year.is_none(), a.year).cmp(&(b.year.is_none(), b.year)),
            Self::Size => Reverse(a.size_bytes).cmp(&Reverse(b.size_bytes)),
        };
        first
            .then_with(|| a.sort_name.cmp(&b.sort_name))
            .then_with(|| a.year.cmp(&b.year))
            .then_with(|| a.id.cmp(&b.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::titles::tests::film;

    fn names(sort: Sort, query: &str) -> Vec<String> {
        let mut titles = vec![
            film("The Wind", Some(1928), &[]),
            film("Élan", None, &[]),
            film("Faust", Some(1926), &[]),
        ];
        titles[0].size_bytes = 5;
        titles[1].added_at = "2026-05-01T00:00:00.000Z".into();
        let order = sort.arrange(&titles, &SearchText::new(query));
        order
            .into_iter()
            .map(|index| titles[index].name.clone())
            .collect()
    }

    #[test]
    fn sorts_every_way() {
        assert_eq!(names(Sort::Name, ""), ["Élan", "Faust", "The Wind"]);
        assert_eq!(names(Sort::Year, ""), ["Faust", "The Wind", "Élan"]);
        assert_eq!(names(Sort::Size, ""), ["Élan", "Faust", "The Wind"]);
        assert_eq!(names(Sort::Added, ""), ["Élan", "Faust", "The Wind"]);
    }

    #[test]
    fn keeps_only_what_matches() {
        assert_eq!(names(Sort::Name, "elan"), ["Élan"]);
    }

    #[test]
    fn remembers_by_key() {
        for sort in Sort::ALL {
            assert_eq!(Sort::from_key(sort.key()), Some(sort));
        }
        assert_eq!(Sort::from_key("other"), None);
    }
}
