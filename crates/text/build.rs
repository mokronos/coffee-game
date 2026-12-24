//! Finds the languages in `locales/` and lists every English message with its arguments, so that `tr!` can check them.

use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

use fluent_syntax::ast::Entry;

#[path = "src/arguments.rs"]
mod arguments;

fn inside(folder: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(folder).expect("the folder is there").map(|entry| entry.expect("it can be read").path()).collect();
    paths.sort();
    paths
}

fn main() {
    println!("cargo:rerun-if-changed=locales");
    let locales = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets it")).join("locales");
    let mut code = String::from("static SOURCES: &[(&str, &[(&str, &str)])] = &[\n");
    let mut messages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for folder in inside(&locales).into_iter().filter(|path| path.is_dir()) {
        let language = folder.file_name().expect("a folder has a name").to_string_lossy().into_owned();
        write!(code, "({language:?}, &[").expect("strings can be written to");
        for file in inside(&folder) {
            println!("cargo:rerun-if-changed={}", file.display());
            let name = file.file_name().expect("a file has a name").to_string_lossy();
            write!(code, "({name:?}, include_str!({file:?})),").expect("strings can be written to");
            if language == "en" {
                let source = fs::read_to_string(&file).expect("it can be read");
                let resource = fluent_syntax::parser::parse(source).unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", file.display()));
                for entry in &resource.body {
                    if let Entry::Message(message) = entry {
                        for (id, pattern) in arguments::patterns(message) {
                            assert!(messages.insert(id.clone(), arguments::of(pattern)).is_none(), "{id} is there twice");
                        }
                    }
                }
            }
        }
        code.push_str("]),\n");
    }
    code.push_str("];\nstatic MESSAGES: &[(&str, &[&str])] = &[\n");
    for (id, arguments) in messages {
        writeln!(code, "({id:?}, &{:?}),", arguments.into_iter().collect::<Vec<_>>()).expect("strings can be written to");
    }
    code.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").expect("cargo sets it")).join("locales.rs"), code).expect("the output folder can be written to");
}
