//! The downloads carry the licences of what VeloForge is built from
//! (`packaging/THIRD-PARTY.txt`): is that list still what is built in?

use std::collections::HashSet;

const HOW: &str = "run `python3 tools/licences.py` and commit packaging/THIRD-PARTY.txt";

#[test]
fn the_licences_are_those_of_the_libraries_built_in() {
    let lock = include_str!("../Cargo.lock");
    let value = |line: &str, key: &str| {
        line.strip_prefix(key)?
            .strip_prefix(" = ")
            .map(|v| v.trim_matches('"').to_string())
    };
    let mut locked = HashSet::new();
    let mut name = String::new();
    for line in lock.lines() {
        if let Some(n) = value(line, "name") {
            name = n;
        } else if let Some(v) = value(line, "version") {
            locked.insert(format!("{name} {v}"));
        }
    }
    let listed: Vec<&str> = include_str!("../packaging/THIRD-PARTY.txt")
        .lines()
        .skip_while(|l| *l != "LIBRARIES")
        .skip(2)
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.split(": ").next())
        .collect();
    assert!(listed.len() > 100, "the list of libraries is gone: {HOW}");
    for library in &listed {
        assert!(
            locked.contains(*library),
            "{library} is no longer built in: {HOW}"
        );
    }
    // What Cargo.toml asks for (but not what only builds the program).
    let names: HashSet<&str> = listed.iter().filter_map(|l| l.split(' ').next()).collect();
    let mut wanted = false;
    for line in include_str!("../Cargo.toml").lines() {
        if line.starts_with('[') {
            wanted = line.ends_with("dependencies]") && !line.contains("build-");
        } else if let (true, Some((name, _))) = (wanted, line.split_once(" = ")) {
            assert!(names.contains(name), "{name} is not listed: {HOW}");
        }
    }
}
