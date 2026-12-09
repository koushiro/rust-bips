use bip0039::BuiltInLanguage;
use clap::ValueEnum;
use serde::Serialize;

#[derive(Clone, Copy, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    English,
    ChineseSimplified,
    ChineseTraditional,
    Czech,
    French,
    Italian,
    Japanese,
    Korean,
    Portuguese,
    Spanish,
}

impl Language {
    pub const fn name(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::ChineseSimplified => "chinese-simplified",
            Self::ChineseTraditional => "chinese-traditional",
            Self::Czech => "czech",
            Self::French => "french",
            Self::Italian => "italian",
            Self::Japanese => "japanese",
            Self::Korean => "korean",
            Self::Portuguese => "portuguese",
            Self::Spanish => "spanish",
        }
    }
}

impl From<Language> for BuiltInLanguage {
    fn from(language: Language) -> Self {
        match language {
            Language::English => Self::English,
            Language::ChineseSimplified => Self::ChineseSimplified,
            Language::ChineseTraditional => Self::ChineseTraditional,
            Language::Czech => Self::Czech,
            Language::French => Self::French,
            Language::Italian => Self::Italian,
            Language::Japanese => Self::Japanese,
            Language::Korean => Self::Korean,
            Language::Portuguese => Self::Portuguese,
            Language::Spanish => Self::Spanish,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::ValueEnum;

    use super::Language;

    #[test]
    fn names_match_clap_possible_values() {
        for &language in Language::value_variants() {
            let expected = language.to_possible_value().expect("all languages have a name");
            assert_eq!(language.name(), expected.get_name());
        }
    }
}
