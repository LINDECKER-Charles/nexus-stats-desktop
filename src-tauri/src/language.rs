use nexus_stats_core::domain::LanguagePreference;

/// Languages the shell can speak: notifications and tray menu. The UI has its own dictionaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Fr,
}

impl Language {
    pub fn resolve(preference: LanguagePreference) -> Self {
        match preference {
            LanguagePreference::En => Self::En,
            LanguagePreference::Fr => Self::Fr,
            LanguagePreference::System => Self::from_locale(sys_locale::get_locale().as_deref()),
        }
    }

    fn from_locale(locale: Option<&str>) -> Self {
        let primary = locale.and_then(|locale| locale.split(['-', '_']).next());
        match primary {
            Some(tag) if tag.eq_ignore_ascii_case("fr") => Self::Fr,
            _ => Self::En,
        }
    }

    pub const fn pick<T: Copy>(self, en: T, fr: T) -> T {
        match self {
            Self::En => en,
            Self::Fr => fr,
        }
    }

    /// French counts zero as singular, English as plural.
    pub const fn is_plural(self, count: u64) -> bool {
        match self {
            Self::En => count != 1,
            Self::Fr => count > 1,
        }
    }

    /// Groups thousands: `12,345` in English, `12 345` with narrow no-break spaces in French.
    pub fn number(self, value: u64) -> String {
        let separator = self.pick(',', '\u{202f}');
        let digits = value.to_string();
        let mut grouped = String::with_capacity(digits.len() + digits.len() / 3 * 3);
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                grouped.push(separator);
            }
            grouped.push(digit);
        }
        grouped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_primary_language_of_a_locale() {
        for (locale, expected) in [
            (Some("fr-FR"), Language::Fr),
            (Some("fr_CA.UTF-8"), Language::Fr),
            (Some("FR"), Language::Fr),
            (Some("en-US"), Language::En),
            (Some("frr-DE"), Language::En),
            (Some("de-DE"), Language::En),
            (None, Language::En),
        ] {
            assert_eq!(Language::from_locale(locale), expected, "{locale:?}");
        }
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(Language::En.number(0), "0");
        assert_eq!(Language::En.number(999), "999");
        assert_eq!(Language::En.number(1_000), "1,000");
        assert_eq!(Language::En.number(12_345_678), "12,345,678");
        assert_eq!(Language::Fr.number(12_345), "12\u{202f}345");
    }

    #[test]
    fn zero_is_singular_in_french_only() {
        assert!(Language::En.is_plural(0));
        assert!(!Language::Fr.is_plural(0));
        assert!(!Language::En.is_plural(1));
        assert!(Language::Fr.is_plural(2));
    }
}
