use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Text prepared for searching, where accents and case don't matter.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct SearchText(String);

impl SearchText {
    pub fn new(text: &str) -> Self {
        let mut folded = String::with_capacity(text.len());
        for letter in text.nfd().filter(|letter| !is_combining_mark(*letter)) {
            match letter {
                'ß' | 'ẞ' => folded.push_str("ss"),
                'æ' | 'Æ' => folded.push_str("ae"),
                'œ' | 'Œ' => folded.push_str("oe"),
                'ø' | 'Ø' => folded.push('o'),
                'ł' | 'Ł' => folded.push('l'),
                'đ' | 'Đ' | 'ð' | 'Ð' => folded.push('d'),
                'ı' => folded.push('i'),
                '’' | '‘' => folded.push('\''),
                other => folded.extend(other.to_lowercase()),
            }
        }
        Self(folded)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether every word of `query` begins a word of this text. Finding it in the middle of
    /// words too would list every comedy for "me".
    pub fn matches(&self, query: &SearchText) -> bool {
        query
            .0
            .split_whitespace()
            .all(|word| self.has_word_from(word))
    }

    fn has_word_from(&self, start: &str) -> bool {
        // Chinese and Japanese, among others, put no spaces between words.
        if !start.is_ascii() {
            return self.0.contains(start);
        }
        self.0.match_indices(start).any(|(index, _)| {
            let before = self.0[..index].chars().next_back();
            before.is_none_or(|letter| !letter.is_alphanumeric())
        })
    }

    pub fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finds(text: &str, query: &str) -> bool {
        SearchText::new(text).matches(&SearchText::new(query))
    }

    #[test]
    fn ignores_accents_and_case() {
        assert!(finds("Amélie 2001", "AMELIE"));
        assert!(finds("Amelie", "amélie"));
        assert!(finds("Smørrebrød Straße", "smorrebrod strasse"));
        assert!(finds("L’Atalante", "l'atalante"));
    }

    #[test]
    fn wants_every_word_in_any_order() {
        assert!(finds("The General 1926 Comedy", "1926 general"));
        assert!(!finds("The General 1926 Comedy", "general 1927"));
        assert!(finds("anything", "   "));
    }

    #[test]
    fn looks_at_the_beginnings_of_words() {
        assert!(finds("Metropolis 1927 Drama", "me"));
        assert!(!finds("City Lights 1931 Comedy", "me"));
        assert!(finds("L'Atalante", "ata"));
        assert!(finds("東京物語", "物語"));
    }
}
