use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

const SITE: &str = "https://www.nexusmods.com";

/// Everything but the characters RFC 3986 leaves unreserved.
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub fn profile_url(member_name: &str) -> String {
    format!(
        "{SITE}/profile/{}",
        utf8_percent_encode(member_name, PATH_SEGMENT)
    )
}

pub fn mod_url(game_domain: &str, mod_id: u32) -> String {
    format!(
        "{SITE}/{}/mods/{mod_id}",
        utf8_percent_encode(game_domain, PATH_SEGMENT)
    )
}

/// Identifies a mod on the website.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModLink {
    game_domain: String,
    mod_id: u32,
}

/// Mods whose page a text links to, whatever the age of the link: with or without a scheme, `www`,
/// `/games`, a query or a trailing slash.
pub fn mod_links(text: &str) -> Vec<ModLink> {
    const HOST: &str = "nexusmods.com/";
    let text = text.to_ascii_lowercase();
    text.match_indices(HOST)
        .filter(|(start, _)| !text[..*start].ends_with(is_name_character))
        .filter_map(|(start, host)| mod_link(&text[start + host.len()..]))
        .collect()
}

/// Expects what follows the host, in lower case.
fn mod_link(path: &str) -> Option<ModLink> {
    let path = path.strip_prefix("games/").unwrap_or(path);
    let (game_domain, page) = path.split_once("/mods/")?;
    let id_end = page
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(page.len());
    let is_whole = !page[id_end..].starts_with(is_name_character);
    let is_domain = !game_domain.is_empty() && game_domain.chars().all(is_name_character);
    (is_whole && is_domain).then_some(ModLink {
        game_domain: game_domain.to_owned(),
        mod_id: page[..id_end].parse().ok()?,
    })
}

fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '-' | '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_form_of_a_link_to_a_mod() {
        let link = |mod_id| ModLink {
            game_domain: "somegame".to_owned(),
            mod_id,
        };
        for text in [
            "https://www.nexusmods.com/somegame/mods/42",
            "http://nexusmods.com/somegame/mods/42/",
            "Mod :nexusmods.com/SomeGame/mods/42.",
            "(https://www.nexusmods.com/games/somegame/mods/42)",
            "https://www.nexusmods.com/somegame/mods/42?tab=files#top",
            "https://next.NexusMods.com/somegame/mods/42\nnext line",
        ] {
            assert_eq!(mod_links(text), [link(42)], "{text}");
        }
        let two = "é nexusmods.com/somegame/mods/1, nexusmods.com/somegame/mods/2é nexusmods.com/";
        assert_eq!(
            mod_links(two),
            [link(1)],
            "a word stuck to the number is not a number"
        );
        assert_eq!(mod_links(&mod_url("somegame", 42)), [link(42)]);
    }

    #[test]
    fn ignores_what_only_looks_like_one() {
        for text in [
            "https://evilnexusmods.com/somegame/mods/42",
            "https://nexusmods.com.example.com/somegame/mods/42",
            "https://www.nexusmods.com/somegame/mods/",
            "https://www.nexusmods.com/somegame/mods/99999999999",
            "https://www.nexusmods.com/somegame/images/42",
            "https://www.nexusmods.com/mods/42",
            "https://www.nexusmods.com/users/42 and /mods/42",
            "https://www.nexusmods.com/somegame/collections/a/mods/42",
        ] {
            assert_eq!(mod_links(text), [], "{text}");
        }
    }

    #[test]
    fn builds_public_pages() {
        assert_eq!(
            mod_url("somegame", 42),
            "https://www.nexusmods.com/somegame/mods/42"
        );
        assert_eq!(
            profile_url("Jane Doe/é_1"),
            "https://www.nexusmods.com/profile/Jane%20Doe%2F%C3%A9_1"
        );
    }
}
