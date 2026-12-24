//! Interface text in the languages of the Nodalia suite. English is the key; every other
//! language is a table in `i18n/<code>.tsv` (English, a tab, the translation).
//! Text that comes from the daemon (errors, routing explanations) stays as the daemon sends it.

use std::collections::HashMap;
use std::sync::OnceLock;

macro_rules! catalogs {
    ($($code:literal),* $(,)?) => {
        const CATALOGS: &[(&str, &str)] = &[$(($code, include_str!(concat!("i18n/", $code, ".tsv")))),*];
    };
}

catalogs!(
    "ar", "bg", "bs", "cs", "da", "de", "es", "fi", "fr", "he", "hu", "id", "it", "ja", "ka", "ko", "nb",
    "nl", "pl", "pt-br", "ro", "ru", "sr", "sv", "tr", "uk", "vi", "zh-hans", "zh-hant",
);

/// The catalog code for a locale name such as `pt_BR.UTF-8` or `zh-TW`; `None` means English.
fn code_for(locale: &str) -> Option<&'static str> {
    let name = locale.split(['.', '@']).next().unwrap_or_default().to_ascii_lowercase().replace('_', "-");
    let mut parts = name.split('-');
    let language = match parts.next().unwrap_or_default() {
        "no" | "nn" => "nb",
        "iw" => "he",
        "in" => "id",
        other => other,
    };
    let code = match language {
        "zh" if parts.any(|part| matches!(part, "hant" | "tw" | "hk" | "mo")) => "zh-hant",
        "zh" => "zh-hans",
        "pt" => "pt-br",
        other => other,
    };
    CATALOGS.iter().map(|(known, _)| *known).find(|known| *known == code)
}

fn system_locale() -> String {
    ["LUMBRE_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|value| !value.is_empty()))
        .or_else(sys_locale::get_locale)
        .unwrap_or_default()
}

fn parse(table: &'static str) -> HashMap<&'static str, &'static str> {
    table.lines().filter_map(|line| line.split_once('\t')).collect()
}

fn translations() -> &'static HashMap<&'static str, &'static str> {
    static CURRENT: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    CURRENT.get_or_init(|| {
        let code = code_for(&system_locale());
        CATALOGS
            .iter()
            .find(|(known, _)| Some(*known) == code)
            .map(|(_, table)| parse(table))
            .unwrap_or_default()
    })
}

/// The catalog code in use; `en` when the text is English.
pub fn code() -> &'static str {
    code_for(&system_locale()).unwrap_or("en")
}

/// The text in the system language, or the English key itself.
pub fn tr(english: &'static str) -> &'static str {
    translations().get(english).copied().unwrap_or(english)
}

/// `tr` for a text with `{name}` placeholders.
pub fn trf(english: &'static str, values: &[(&str, &str)]) -> String {
    fill(tr(english), values)
}

/// One pass over the template, so a value containing braces is never expanded again.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let replaced = after.split_once('}').and_then(|(name, tail)| {
            values.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value, tail))
        });
        match replaced {
            Some((value, tail)) => {
                out.push_str(value);
                rest = tail;
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(name, _)| name)).collect()
    }

    /// Every literal passed to `tr` or `trf` in the interface sources.
    fn used() -> BTreeSet<String> {
        let mut keys = BTreeSet::new();
        for source in [include_str!("app.rs"), include_str!("worker.rs")] {
            for marker in ["tr(", "trf("] {
                for (at, _) in source.match_indices(marker) {
                    if source[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let rest = source[at + marker.len()..].trim_start();
                    if let Some(literal) = rest.strip_prefix('"').and_then(|r| r.split('"').next()) {
                        keys.insert(literal.to_owned());
                    }
                }
            }
        }
        keys
    }

    #[test]
    fn every_catalog_translates_every_string() {
        let keys = used();
        assert!(keys.len() > 60, "{keys:?}");
        for (code, table) in CATALOGS {
            let table = parse(table);
            for key in &keys {
                let text = table.get(key.as_str()).copied().unwrap_or_default();
                assert!(!text.trim().is_empty(), "{code}: {key}");
                assert_eq!(placeholders(key), placeholders(text), "{code}: {key}");
            }
        }
    }

    #[test]
    fn locales_map_to_catalogs() {
        assert_eq!(code_for("es_ES.UTF-8"), Some("es"));
        assert_eq!(code_for("pt_PT"), Some("pt-br"));
        assert_eq!(code_for("zh_TW"), Some("zh-hant"));
        assert_eq!(code_for("zh-CN"), Some("zh-hans"));
        assert_eq!(code_for("nn_NO"), Some("nb"));
        assert_eq!(code_for("en_GB"), None);
        assert_eq!(code_for("C"), None);
    }

    #[test]
    fn values_are_not_expanded_twice() {
        assert_eq!(fill("{a} and {b} {", &[("a", "{b}"), ("b", "x")]), "{b} and x {");
    }
}
