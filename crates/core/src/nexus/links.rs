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

#[cfg(test)]
mod tests {
    use super::*;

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
