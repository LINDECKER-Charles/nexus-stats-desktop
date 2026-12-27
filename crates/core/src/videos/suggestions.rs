//! Guesses which mods a video is about, from what its author wrote. Only ever proposed to the user.

use super::words::words;
use crate::domain::ModRef;
use crate::nexus::{ModLink, mod_links};

/// Shorter names are too often ordinary words, or initials such as HD.
const MIN_NAME_LETTERS: usize = 4;

pub struct Suggester {
    candidates: Vec<Candidate>,
}

struct Candidate {
    reference: ModRef,
    link: Option<ModLink>,
    /// Empty when the name is too short to be looked for.
    name: Vec<String>,
}

impl Suggester {
    pub fn new(mods: Vec<ModRef>) -> Self {
        let candidates = mods.into_iter().map(Candidate::new).collect();
        Self { candidates }
    }

    /// Mods whose address is in the description or, failing that, whose whole name is in the title.
    pub fn suggest(&self, title: &str, description: &str) -> Vec<ModRef> {
        let links = mod_links(description);
        let linked = self.select(|it| it.link.as_ref().is_some_and(|link| links.contains(link)));
        if !linked.is_empty() {
            return linked;
        }
        let title = words(title);
        self.select(|candidate| candidate.is_named_in(&title))
    }

    fn select(&self, is_selected: impl Fn(&Candidate) -> bool) -> Vec<ModRef> {
        self.candidates
            .iter()
            .filter(|candidate| is_selected(candidate))
            .map(|candidate| candidate.reference.clone())
            .collect()
    }
}

impl Candidate {
    fn new(reference: ModRef) -> Self {
        let mut name = words(&reference.name);
        let letters: usize = name.iter().map(|word| word.chars().count()).sum();
        if letters < MIN_NAME_LETTERS {
            name.clear();
        }
        Self {
            link: mod_links(&reference.url).pop(),
            name,
            reference,
        }
    }

    fn is_named_in(&self, title: &[String]) -> bool {
        !self.name.is_empty()
            && title
                .windows(self.name.len())
                .any(|words| words == self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus::mod_url;

    fn suggester_of(mods: &[(&str, u32)]) -> Suggester {
        let reference = |(name, id): &(&str, u32)| ModRef {
            uid: id.to_string(),
            name: (*name).to_owned(),
            game_name: "Some Game".to_owned(),
            url: mod_url("somegame", *id),
            thumbnail_url: None,
            adult_content: false,
        };
        Suggester::new(mods.iter().map(reference).collect())
    }

    fn names(suggester: &Suggester, title: &str, description: &str) -> Vec<String> {
        let mods = suggester.suggest(title, description);
        mods.into_iter().map(|it| it.name).collect()
    }

    #[test]
    fn a_link_in_the_description_comes_before_the_title() {
        let suggester = suggester_of(&[("Better Lanterns", 12), ("Quiet Doors", 123)]);
        let link = "Get it: https://www.nexusmods.com/somegame/mods/123 enjoy";
        assert_eq!(
            names(&suggester, "Better Lanterns", link),
            ["Quiet Doors"],
            "mod 12 is not mod 123"
        );
        let other_game = "https://www.nexusmods.com/othergame/mods/12";
        assert_eq!(names(&suggester, "My video", other_game), [""; 0]);
        assert_eq!(
            names(&suggester, "Better Lanterns", other_game),
            ["Better Lanterns"]
        );
    }

    #[test]
    fn a_title_has_to_hold_the_whole_name() {
        let suggester = suggester_of(&[("Épées d'Éther", 1), ("Lantern", 2), ("HD", 3), ("!!", 4)]);
        let cases = [
            ("EPEES D'ETHER - présentation", vec!["Épées d'Éther"]),
            ("Mes épées d’éther", vec!["Épées d'Éther"]),
            ("Épées de feu", vec![]),
            ("Better Lanterns", vec![]),
            ("A [Lantern] in the dark", vec!["Lantern"]),
            ("HD textures !!", vec![]),
            ("", vec![]),
        ];
        for (title, expected) in cases {
            assert_eq!(names(&suggester, title, "HD Lantern"), expected, "{title}");
        }
    }
}
