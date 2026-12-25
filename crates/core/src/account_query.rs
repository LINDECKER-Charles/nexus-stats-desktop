use percent_encoding::percent_decode_str;
use reqwest::Url;

use crate::error::{CoreError, CoreResult};

/// Well above the longest username Nexus Mods accepts.
const MAX_NAME_CHARS: usize = 100;
const MAX_QUERY_CHARS: usize = 500;
const HOST: &str = "nexusmods.com";

/// What the user typed to designate an account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountQuery {
    Name(String),
    MemberId(u32),
}

impl AccountQuery {
    /// Accepts a username, or the address of a profile with or without its scheme.
    pub fn parse(input: &str) -> CoreResult<Self> {
        let input = input.trim();
        if input.chars().count() > MAX_QUERY_CHARS {
            return Err(invalid("too long"));
        }
        // A username cannot hold a slash, an address always does.
        if input.contains('/') {
            parse_url(input)
        } else {
            name(input)
        }
    }
}

fn parse_url(input: &str) -> CoreResult<AccountQuery> {
    let absolute = if input.contains("://") {
        input.to_owned()
    } else {
        format!("https://{input}")
    };
    let url = Url::parse(&absolute).map_err(|_| invalid("malformed address"))?;
    if !matches!(url.scheme(), "http" | "https") || !url.host_str().is_some_and(is_nexus_mods) {
        return Err(invalid("not a Nexus Mods address"));
    }
    let segments: Vec<&str> = url.path_segments().into_iter().flatten().collect();
    // Older addresses start with the domain of a game: /somegame/users/123.
    match segments.as_slice() {
        ["profile", member, ..] | [_, "profile", member, ..] => {
            let decoded = percent_decode_str(member)
                .decode_utf8()
                .map_err(|_| invalid("malformed address"))?;
            name(decoded.trim())
        }
        ["users", id, ..] | [_, "users", id, ..] => id
            .parse()
            .map(AccountQuery::MemberId)
            .map_err(|_| invalid("malformed member identifier")),
        _ => Err(invalid("not the address of a profile")),
    }
}

fn is_nexus_mods(host: &str) -> bool {
    host == HOST
        || host
            .strip_suffix(HOST)
            .is_some_and(|subdomain| subdomain.ends_with('.'))
}

fn name(text: &str) -> CoreResult<AccountQuery> {
    if text.is_empty() {
        return Err(invalid("empty username"));
    }
    if text.chars().count() > MAX_NAME_CHARS {
        return Err(invalid("too long"));
    }
    if text.chars().any(char::is_control) {
        return Err(invalid("unexpected characters"));
    }
    Ok(AccountQuery::Name(text.to_owned()))
}

fn invalid(reason: &str) -> CoreError {
    CoreError::InvalidInput(format!("account: {reason}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_names_and_profile_addresses() {
        let jane = || AccountQuery::Name("Jane Doe".to_owned());
        let cases = [
            ("  Jane Doe ", jane()),
            ("v1.2", AccountQuery::Name("v1.2".to_owned())),
            ("https://www.nexusmods.com/profile/Jane%20Doe", jane()),
            ("https://www.nexusmods.com/profile/Jane Doe/mods", jane()),
            ("http://nexusmods.com/profile/Jane%20Doe?tab=x#y", jane()),
            ("www.nexusmods.com/profile/Jane%20Doe/", jane()),
            ("NEXUSMODS.com/users/42", AccountQuery::MemberId(42)),
            (
                "https://www.nexusmods.com/users/42?tab=user+files",
                AccountQuery::MemberId(42),
            ),
            (
                "https://www.nexusmods.com/somegame/users/42",
                AccountQuery::MemberId(42),
            ),
            (
                "nexusmods.com/profile/%C3%89lodie",
                AccountQuery::Name("Élodie".to_owned()),
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(AccountQuery::parse(input).unwrap(), expected, "{input}");
        }
    }

    #[test]
    fn refuses_everything_else() {
        let long = "a".repeat(MAX_NAME_CHARS + 1);
        let endless = "a/".repeat(MAX_QUERY_CHARS);
        let cases = [
            "",
            "   ",
            "a\nb",
            &long,
            &endless,
            "https://example.com/profile/Jane",
            "https://nexusmods.com.example.com/profile/Jane",
            "https://evilnexusmods.com/profile/Jane",
            "ftp://nexusmods.com/profile/Jane",
            "https://www.nexusmods.com/somegame/mods/12",
            "https://www.nexusmods.com/profile/",
            "https://www.nexusmods.com/profile/%FF",
            "https://www.nexusmods.com/users/abc",
            "https://www.nexusmods.com/users/99999999999",
            "https://www.nexusmods.com",
        ];
        for input in cases {
            assert!(
                matches!(AccountQuery::parse(input), Err(CoreError::InvalidInput(_))),
                "{input}"
            );
        }
    }
}
