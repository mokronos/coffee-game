//! Everything the game says, in every language it speaks. The words are in `locales/<language>/*.ftl`.

use std::{
    collections::HashMap,
    fmt::Debug,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

use fluent_bundle::{FluentArgs, FluentResource, concurrent::FluentBundle};
use fluent_syntax::ast::Entry;

pub use fluent_bundle::FluentValue;

mod arguments;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

const ENGLISH: &str = "en";

struct Catalogue {
    /// Whatever needs no arguments.
    plain: HashMap<String, &'static str>,
    bundle: FluentBundle<FluentResource>,
}

static CATALOGUES: [OnceLock<Catalogue>; SOURCES.len()] = [const { OnceLock::new() }; SOURCES.len()];
static SPOKEN: AtomicUsize = AtomicUsize::new(home());

const fn home() -> usize {
    let mut i = 0;
    while !same(SOURCES[i].0, ENGLISH) {
        i += 1;
    }
    i
}

const fn same(a: &str, b: &str) -> bool {
    compare(a, b) == 0
}

const fn compare(a: &str, b: &str) -> i8 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() && i < b.len() {
        if a[i] != b[i] {
            return if a[i] < b[i] { -1 } else { 1 };
        }
        i += 1;
    }
    if a.len() == b.len() { 0 } else if a.len() < b.len() { -1 } else { 1 }
}

/// Stops the build if there is no such English message, or if it wants other arguments.
pub const fn check(id: &str, given: &[&str]) {
    let (mut lo, mut hi) = (0, MESSAGES.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        match compare(MESSAGES[mid].0, id) {
            0 => {
                let wanted = MESSAGES[mid].1;
                assert!(wanted.len() == given.len(), "this message has a different number of arguments");
                let mut i = 0;
                while i < wanted.len() {
                    let mut j = 0;
                    while !same(wanted[i], given[j]) {
                        j += 1;
                        assert!(j < given.len(), "an argument of this message is missing");
                    }
                    i += 1;
                }
                return;
            }
            -1 => lo = mid + 1,
            _ => hi = mid,
        }
    }
    panic!("there is no such message in locales/en");
}

/// `tr!("bed-sleep")` is a `&'static str`, `tr!("price", coins = 3)` a `String`.
#[macro_export]
macro_rules! tr {
    ($id:literal) => {{
        const { $crate::check($id, &[]) };
        $crate::text($id)
    }};
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        const { $crate::check($id, &[$(stringify!($name)),+]) };
        $crate::phrase($id, &[$((stringify!($name), $crate::FluentValue::from($value))),+])
    }};
}

fn catalogue(language: usize) -> &'static Catalogue {
    CATALOGUES[language].get_or_init(|| {
        let (code, files) = SOURCES[language];
        let mut bundle = FluentBundle::new_concurrent(vec![code.parse().expect("folders are named after languages")]);
        bundle.set_use_isolating(false);
        let mut ids = Vec::new();
        for (file, source) in files {
            let resource = FluentResource::try_new(source.to_string()).unwrap_or_else(|(_, errors)| panic!("{code}/{file}: {errors:?}"));
            ids.extend(resource.entries().filter_map(|entry| if let Entry::Message(message) = entry { Some(message) } else { None }).flat_map(|message| {
                arguments::patterns(message).into_iter().filter(|(_, pattern)| arguments::of(pattern).is_empty()).map(|(id, _)| id)
            }));
            bundle.add_resource(resource).unwrap_or_else(|errors| panic!("{code}/{file}: {errors:?}"));
        }
        let plain = ids.into_iter().map(|id| {
            let text = format(&bundle, &id, None).expect("it was just listed");
            (id, &*text.leak())
        });
        Catalogue { plain: plain.collect(), bundle }
    })
}

fn format(bundle: &FluentBundle<FluentResource>, address: &str, arguments: Option<&FluentArgs>) -> Option<String> {
    let (id, attribute) = address.split_once('.').map_or((address, None), |(id, attribute)| (id, Some(attribute)));
    let message = bundle.get_message(id)?;
    let pattern = match attribute {
        Some(attribute) => message.get_attribute(attribute)?.value(),
        None => message.value()?,
    };
    Some(bundle.format_pattern(pattern, arguments, &mut Vec::new()).into_owned())
}

/// The spoken language, and English for whatever it has no words for yet.
fn tongues() -> [&'static Catalogue; 2] {
    [catalogue(SPOKEN.load(Ordering::Relaxed)), catalogue(home())]
}

pub fn has(id: &str) -> bool {
    tongues().iter().any(|c| c.plain.contains_key(id))
}

/// A text without arguments. Prefer `tr!` where the id is known, because that is checked by the compiler.
pub fn text(id: &str) -> &'static str {
    tongues().iter().find_map(|c| c.plain.get(id)).copied().unwrap_or_else(|| panic!("there is no text for {id}"))
}

pub fn phrase(id: &str, arguments: &[(&str, FluentValue)]) -> String {
    let arguments: FluentArgs = arguments.iter().map(|(name, value)| (name.to_string(), value.clone())).collect();
    tongues().iter().find_map(|c| format(&c.bundle, id, Some(&arguments))).unwrap_or_else(|| panic!("there is no text for {id}"))
}

/// `RoundTable`, `"Round table"` and `round_table` all become `round-table`.
fn slug(which: &impl Debug) -> String {
    let mut slug = String::new();
    for c in format!("{which:?}").chars() {
        match c {
            ' ' | '_' => slug.push('-'),
            c if c.is_ascii_uppercase() => {
                if slug.ends_with(|c: char| c.is_ascii_alphanumeric()) {
                    slug.push('-');
                }
                slug.push(c.to_ascii_lowercase());
            }
            c if c.is_alphanumeric() || c == '-' => slug.push(c),
            _ => {}
        }
    }
    slug
}

/// What a thing is called: `material-round-table`.
pub fn name(group: &str, which: impl Debug) -> &'static str {
    text(&format!("{group}-{}", slug(&which)))
}

/// Something else about it: `material-round-table.about`.
pub fn said(group: &str, which: impl Debug, what: &str) -> &'static str {
    text(&format!("{group}-{}.{what}", slug(&which)))
}

/// Several things that can be said, one in each line. Languages may have more or fewer of them.
pub fn lines(group: &str, which: impl Debug, what: &str) -> Vec<&'static str> {
    said(group, which, what).lines().collect()
}

/// A name in the middle of a sentence. German nouns keep their capital letter.
pub fn inside(name: &str) -> String {
    if text("language.nouns") == "capital" {
        return name.into();
    }
    let mut letters = name.chars();
    letters.next().map_or(String::new(), |first| first.to_lowercase().chain(letters).collect())
}

/// The beginning of a sentence.
pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

/// A number with so many decimals, written as it is usual here.
pub fn decimal(value: f32, places: usize) -> String {
    format!("{value:.places$}").replace('.', text("language.point"))
}

/// The codes of all languages.
pub fn languages() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().map(|(code, _)| *code)
}

/// What a language calls itself.
pub fn own_name(code: &str) -> &'static str {
    let language = SOURCES.iter().position(|(c, _)| *c == code).expect("it is one of `languages`");
    catalogue(language).plain["language"]
}

pub fn spoken() -> &'static str {
    SOURCES[SPOKEN.load(Ordering::Relaxed)].0
}

pub fn speak(code: &str) {
    if let Some(language) = SOURCES.iter().position(|(c, _)| *c == code) {
        SPOKEN.store(language, Ordering::Relaxed);
    }
}

/// The first language of the system that the game speaks.
pub fn preferred() -> &'static str {
    sys_locale::get_locales().find_map(|wanted| languages().find(|code| wanted.split(['-', '_']).next() == Some(code))).unwrap_or(ENGLISH)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    fn messages(language: usize) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
        let (code, files) = SOURCES[language];
        let mut all = BTreeMap::new();
        for (file, source) in files {
            let resource = FluentResource::try_new(source.to_string()).map_err(|(_, errors)| format!("{code}/{file}: {errors:?}"))?;
            for entry in resource.entries() {
                if let Entry::Message(message) = entry {
                    for (id, pattern) in arguments::patterns(message) {
                        if all.insert(id.clone(), arguments::of(pattern)).is_some() {
                            return Err(format!("{code}/{file}: {id} is there twice"));
                        }
                    }
                }
            }
        }
        Ok(all)
    }

    /// Fluent takes an indented `#` for a part of the text.
    #[test]
    fn no_comment_is_read_out() {
        for (code, file, source) in SOURCES.iter().flat_map(|(code, files)| files.iter().map(move |(file, source)| (code, file, source))) {
            assert!(!source.lines().any(|line| line.starts_with(' ') && line.trim_start().starts_with('#')), "{code}/{file} has an indented comment");
        }
    }

    #[test]
    fn no_language_says_something_else_than_english() {
        let english = messages(home()).expect("the build has read it");
        let mut wrong = Vec::new();
        for (language, (code, _)) in SOURCES.iter().enumerate() {
            match messages(language) {
                Err(problem) => wrong.push(problem),
                Ok(messages) => wrong.extend(messages.iter().filter_map(|(id, arguments)| match english.get(id) {
                    None => Some(format!("{code}: {id} is not in English")),
                    Some(wanted) if !arguments.is_subset(wanted) => Some(format!("{code}: {id} asks for {arguments:?}, but there is only {wanted:?}")),
                    _ => None,
                })),
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// A text may choose its words by a name, and names change.
    #[test]
    fn whatever_is_chosen_by_name_has_that_name() {
        const NUMBERS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];
        let mut wrong = Vec::new();
        for (language, (code, files)) in SOURCES.iter().enumerate() {
            let names: BTreeSet<String> = catalogue(language).plain.values().map(|text| text.to_lowercase()).collect();
            for line in files.iter().flat_map(|(_, source)| source.lines()) {
                let key = line.trim_start().trim_start_matches('*').strip_prefix('[').and_then(|rest| rest.split_once(']'));
                if let Some((key, _)) = key.filter(|(key, _)| !NUMBERS.contains(key) && key.parse::<f32>().is_err() && !names.contains(&key.to_lowercase())) {
                    wrong.push(format!("{code}: nothing is called {key}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn plurals_and_cases_follow_the_language() {
        speak("en");
        assert_eq!(phrase("ago-days", &[("count", 1.into())]), "1 day ago");
        assert_eq!(phrase("ago-days", &[("count", 3.into())]), "3 days ago");
        assert_eq!((inside("River clay"), capital("river clay"), decimal(1.25, 1)), ("river clay".into(), "River clay".into(), "1.2".into()));
    }

    /// `cargo test -p coffee-text -- --ignored --nocapture` tells translators what is left.
    #[test]
    #[ignore]
    fn what_is_missing() {
        let english = messages(home()).expect("the build has read it");
        for (language, (code, _)) in SOURCES.iter().enumerate() {
            let known = messages(language).unwrap_or_else(|problem| panic!("{problem}"));
            let missing: Vec<_> = english.keys().filter(|id| !known.contains_key(*id)).collect();
            println!("{code}: {} of {}, missing {missing:#?}", known.len(), english.len());
        }
    }
}
