use super::AppState;
use crate::{
    arg_state::{ArgKind, ArgState},
    settings::Localization,
};
use std::{fmt::Debug, path::PathBuf};
use uuid::Uuid;

// Allow derive macros inside tests to resolve `clap::*` to the correct crate.
#[cfg(all(test, feature = "clap3"))]
extern crate clap3 as clap;
#[cfg(all(test, feature = "clap4"))]
extern crate clap4 as clap;

// ── clap3 tests ──────────────────────────────────────────────────────────────

#[cfg(feature = "clap3")]
use clap3::{Parser, ValueHint};

#[cfg(feature = "clap3")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct Simple {
    #[clap(long)]
    single: String,
    #[clap(long)]
    optional_no_enter: Option<String>,
    #[clap(long)]
    optional_enter: Option<String>,
    #[clap(long)]
    flag_true: bool,
    #[clap(long)]
    flag_false: bool,
    #[clap(long, parse(from_occurrences))]
    occurrences: i32,
}

#[cfg(feature = "clap3")]
#[test]
fn simple() {
    test_app(
        |args| {
            args[0].enter("a");
            args[2].enter("b");
            args[3].set();
            args[5].occurrences(3);
        },
        Simple {
            single: "a".into(),
            optional_no_enter: None,
            optional_enter: Some("b".into()),
            flag_true: true,
            flag_false: false,
            occurrences: 3,
        },
    )
}

#[cfg(feature = "clap3")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct ForbidEmpty {
    #[clap(long, forbid_empty_values = true)]
    optional_no_empty1: Option<String>,
    #[clap(long, forbid_empty_values = true)]
    optional_no_empty2: Option<String>,
    #[clap(long, forbid_empty_values = true)]
    optional_no_empty3: Option<String>,
}

#[cfg(feature = "clap3")]
#[test]
fn forbid_empty() {
    test_app(
        |args| {
            args[0].enter("a");
            args[2].enter("");
        },
        ForbidEmpty {
            optional_no_empty1: Some("a".into()),
            optional_no_empty2: None,
            optional_no_empty3: None,
        },
    );
}

#[cfg(feature = "clap3")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct OptionalAndDefault {
    required: String,
    optional: Option<String>,
    #[clap(default_value = "d")]
    default: String,
}

#[cfg(feature = "clap3")]
#[test]
fn optional_and_default() {
    test_app(
        |args| args[0].enter("a"),
        OptionalAndDefault {
            required: "a".into(),
            optional: None,
            default: "d".into(),
        },
    );
}

#[cfg(feature = "clap3")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct UseEquals {
    #[clap(long, require_equals = true)]
    long: String,
    #[clap(short, require_equals = true)]
    short: String,
    #[clap(long, require_equals = true, value_hint = ValueHint::AnyPath)]
    path: PathBuf,
    #[clap(long, require_equals = true, possible_values = &["P", "O"])]
    choose: String,
    #[clap(long, require_equals = true)]
    multiple_enter_one: Vec<String>,
    #[clap(long, require_equals = true, multiple_occurrences = true)]
    multiple_occurrences: Vec<String>,
    #[clap(long, parse(from_occurrences))]
    occurrences: i32,
    #[clap(long)]
    flag: bool,
}

#[cfg(feature = "clap3")]
#[test]
fn use_equals() {
    test_app(
        |args| {
            enter_consecutive(args, ["a", "b", "c", "P"]);
            args[4].enter_multiple(["d"]);
            args[5].enter_multiple(["e", "f"]);
            args[6].occurrences(3);
            args[7].set();
        },
        UseEquals {
            long: "a".into(),
            short: "b".into(),
            path: "c".into(),
            choose: "P".into(),
            multiple_enter_one: vec!["d".into()],
            multiple_occurrences: vec!["e".into(), "f".into()],
            occurrences: 3,
            flag: true,
        },
    );
}

#[cfg(feature = "clap3")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct DifferentMultipleValues {
    #[clap(long, require_equals = true)]
    multiple_equals_enter_one: Vec<String>,
    #[clap(long, require_equals = true, multiple_occurrences = true)]
    multiple_occurrences_equals: Vec<String>,
    #[clap(long, multiple_occurrences = true)]
    multiple_occurrences: Vec<String>,
    #[clap(long)]
    multiple: Vec<String>,
    #[clap(long, require_equals = true, use_delimiter = true)]
    multiple_equals_use_delim: Vec<String>,
    #[clap(
        long,
        require_equals = true,
        use_delimiter = true,
        require_delimiter = true
    )]
    multiple_equals_req_delim: Vec<String>,
    #[clap(long, use_delimiter = true)]
    multiple_use_delim: Vec<String>,
    #[clap(long, use_delimiter = true, require_delimiter = true)]
    multiple_req_delim: Vec<String>,
    #[clap(long)]
    multiple_none_entered: Vec<String>,
    #[clap(long, require_equals = true)]
    multiple_equals_none_entered: Vec<String>,
    #[clap(long, use_delimiter = true)]
    multiple_req_delim_none_entered: Vec<String>,
}

#[cfg(feature = "clap3")]
#[test]
fn different_multiple_values() {
    test_app(
        |args| {
            args[0].enter_multiple(["a"]);
            args[1].enter_multiple(["b", "c"]);
            args[2].enter_multiple(["d", "e"]);
            args[3].enter_multiple(["f", "g"]);
            args[4].enter_multiple(["h", "i"]);
            args[5].enter_multiple(["j", "k"]);
            args[6].enter_multiple(["l", "m"]);
            args[7].enter_multiple(["n", "o"]);
        },
        DifferentMultipleValues {
            multiple_equals_enter_one: vec!["a".into()],
            multiple_occurrences_equals: vec!["b".into(), "c".into()],
            multiple_occurrences: vec!["d".into(), "e".into()],
            multiple: vec!["f".into(), "g".into()],
            multiple_equals_use_delim: vec!["h".into(), "i".into()],
            multiple_equals_req_delim: vec!["j".into(), "k".into()],
            multiple_use_delim: vec!["l".into(), "m".into()],
            multiple_req_delim: vec!["n".into(), "o".into()],
            multiple_none_entered: vec![],
            multiple_equals_none_entered: vec![],
            multiple_req_delim_none_entered: vec![],
        },
    )
}

#[cfg(feature = "clap3")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct PositionalBool {
    verbose: bool,
}

#[cfg(feature = "clap3")]
#[test]
fn positional_bool() {
    test_app(|_| {}, PositionalBool { verbose: false });
    test_app(|args| args[0].set(), PositionalBool { verbose: true })
}

#[cfg(feature = "clap3")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct MultipleOccurrences {
    #[clap(short, long, number_of_values(1))]
    a: Vec<PathBuf>,
}

#[cfg(feature = "clap3")]
#[test]
fn multiple_occurrences() {
    test_app(
        |args| args[0].enter_multiple(["a", "b"]),
        MultipleOccurrences {
            a: vec!["a".into(), "b".into()],
        },
    )
}

#[cfg(feature = "clap3")]
fn test_app<C, F>(setup: F, expected: C)
where
    C: clap3::IntoApp + clap3::FromArgMatches + Debug + Eq,
    F: FnOnce(&mut Vec<ArgState>),
{
    let app = C::into_app();
    let localization = Localization::default();
    let mut app_state = AppState::new(&app, &localization);
    setup(&mut app_state.args);
    let args = app_state.get_cmd_args(vec!["_name".into()]).unwrap();
    eprintln!("Args: {:?}", &args[1..]);
    let matches = app.try_get_matches_from(args.iter()).unwrap();
    let c = C::from_arg_matches(&matches).unwrap();
    assert_eq!(c, expected);
}

// ── clap4 tests ──────────────────────────────────────────────────────────────

#[cfg(feature = "clap4")]
use clap4::{Parser, ValueHint};

#[cfg(feature = "clap4")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct Simple {
    #[clap(long)]
    single: String,
    #[clap(long)]
    optional_no_enter: Option<String>,
    #[clap(long)]
    optional_enter: Option<String>,
    #[clap(long)]
    flag_true: bool,
    #[clap(long)]
    flag_false: bool,
    #[clap(long, action = clap::ArgAction::Count)]
    occurrences: u8,
}

#[cfg(feature = "clap4")]
#[test]
fn simple() {
    test_app(
        |args| {
            args[0].enter("a");
            args[2].enter("b");
            args[3].set();
            args[5].occurrences(3);
        },
        Simple {
            single: "a".into(),
            optional_no_enter: None,
            optional_enter: Some("b".into()),
            flag_true: true,
            flag_false: false,
            occurrences: 3,
        },
    )
}

#[cfg(feature = "clap4")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct OptionalAndDefault {
    required: String,
    optional: Option<String>,
    #[clap(default_value = "d")]
    default: String,
}

#[cfg(feature = "clap4")]
#[test]
fn optional_and_default() {
    test_app(
        |args| args[0].enter("a"),
        OptionalAndDefault {
            required: "a".into(),
            optional: None,
            default: "d".into(),
        },
    );
}

#[cfg(feature = "clap4")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct UseEquals {
    #[clap(long, require_equals = true)]
    long: String,
    #[clap(short, require_equals = true)]
    short: String,
    #[clap(long, require_equals = true, value_hint = ValueHint::AnyPath)]
    path: PathBuf,
    #[clap(long, require_equals = true, value_parser(["P", "O"]))]
    choose: String,
    #[clap(long, require_equals = true)]
    multiple_enter_one: Vec<String>,
    #[clap(long, require_equals = true, action = clap::ArgAction::Append)]
    multiple_occurrences: Vec<String>,
    #[clap(long, action = clap::ArgAction::Count)]
    occurrences: u8,
    #[clap(long)]
    flag: bool,
}

#[cfg(feature = "clap4")]
#[test]
fn use_equals() {
    test_app(
        |args| {
            enter_consecutive(args, ["a", "b", "c", "P"]);
            args[4].enter_multiple(["d"]);
            args[5].enter_multiple(["e", "f"]);
            args[6].occurrences(3);
            args[7].set();
        },
        UseEquals {
            long: "a".into(),
            short: "b".into(),
            path: "c".into(),
            choose: "P".into(),
            multiple_enter_one: vec!["d".into()],
            multiple_occurrences: vec!["e".into(), "f".into()],
            occurrences: 3,
            flag: true,
        },
    );
}

// positional_bool is not supported in clap v4 (positional args cannot use SetTrue action)

#[cfg(feature = "clap4")]
#[derive(Debug, Parser, PartialEq, Eq)]
struct MultipleOccurrences {
    #[clap(short, long, num_args(1), action = clap::ArgAction::Append)]
    a: Vec<PathBuf>,
}

#[cfg(feature = "clap4")]
#[test]
fn multiple_occurrences() {
    test_app(
        |args| args[0].enter_multiple(["a", "b"]),
        MultipleOccurrences {
            a: vec!["a".into(), "b".into()],
        },
    )
}

#[cfg(feature = "clap4")]
fn test_app<C, F>(setup: F, expected: C)
where
    C: clap4::CommandFactory + clap4::FromArgMatches + Debug + Eq,
    F: FnOnce(&mut Vec<ArgState>),
{
    let app = C::command();
    let localization = Localization::default();
    let mut app_state = AppState::new(&app, &localization);
    setup(&mut app_state.args);
    let args = app_state.get_cmd_args(vec!["_name".into()]).unwrap();
    eprintln!("Args: {:?}", &args[1..]);
    let matches = app.try_get_matches_from(args.iter()).unwrap();
    let c = C::from_arg_matches(&matches).unwrap();
    assert_eq!(c, expected);
}

// ── shared helpers ────────────────────────────────────────────────────────────

fn enter_consecutive<const N: usize>(args: &mut Vec<ArgState>, vals: [&str; N]) {
    for i in 0..N {
        args[i].enter(vals[i]);
    }
}

impl crate::arg_state::ArgState<'_> {
    fn enter(&mut self, val: &str) {
        if let ArgKind::String { value, .. } = &mut self.kind {
            value.0 = val.to_string();
        } else {
            panic!("Called enter on {:?}", self)
        }
    }

    fn enter_multiple<const N: usize>(&mut self, vals: [&str; N]) {
        if let ArgKind::MultipleStrings { values, .. } = &mut self.kind {
            *values = vals
                .iter()
                .map(|s| (s.to_string(), Uuid::new_v4()))
                .collect()
        } else {
            panic!("Called enter_multiple on {:?}", self)
        }
    }

    fn occurrences(&mut self, val: i32) {
        if let ArgKind::Occurences(i) = &mut self.kind {
            *i = val;
        } else {
            panic!("Called occurrences on {:?}", self)
        }
    }

    fn set(&mut self) {
        if let ArgKind::Bool(b) = &mut self.kind {
            *b = true;
        } else {
            panic!("Called set on {:?}", self)
        }
    }
}
