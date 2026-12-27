//! Comparison of names as people type them: neither case, accents nor punctuation count.

/// Splits a text into bare words.
pub fn words(text: &str) -> Vec<String> {
    let folded: String = text
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|character| !is_combining_mark(*character))
        .fold(
            String::with_capacity(text.len()),
            |mut folded, character| {
                match unaccented(character) {
                    Some(plain) => folded.push_str(plain),
                    None => folded.push(character),
                }
                folded
            },
        );
    folded
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Accents written apart from their letter. A capital `İ` leaves one behind once in lower case.
const fn is_combining_mark(character: char) -> bool {
    matches!(character, '\u{300}'..='\u{36f}')
}

/// Letters of the languages written with the Latin alphabet, already in lower case.
const fn unaccented(character: char) -> Option<&'static str> {
    Some(match character {
        'à'..='å' | 'ā' | 'ă' | 'ą' | 'ǎ' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ď' | 'đ' | 'ð' => "d",
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' => "h",
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
        'ĵ' => "j",
        'ķ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
        'œ' => "oe",
        'ŕ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
        'ß' => "ss",
        'ţ' | 'ť' | 'ț' => "t",
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_bare_words_only() {
        let cases = [
            ("Épées & Œuvres d'Art", vec!["epees", "oeuvres", "d", "art"]),
            ("E\u{301}pe\u{301}es", vec!["epees"]),
            ("  SkyUI_5.2 -- (HD)", vec!["skyui", "5", "2", "hd"]),
            ("Straße İstanbul", vec!["strasse", "istanbul"]),
            ("灯笼 Фонари", vec!["灯笼", "фонари"]),
            ("...", vec![]),
        ];
        for (text, expected) in cases {
            assert_eq!(words(text), expected, "{text}");
        }
    }
}
