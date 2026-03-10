//! Showcases custom fonts
#[cfg(feature = "clap3")]
extern crate clap3 as clap;
#[cfg(feature = "clap4")]
extern crate clap4 as clap;
use clap::{Parser, ValueHint};
use klask::Settings;
use std::{borrow::Cow, path::PathBuf};

#[derive(Parser)]
struct Font {
    #[clap(long, value_hint = ValueHint::AnyPath)]
    żółć: PathBuf,
}

fn main() {
    let mut settings = Settings::default();
    settings.custom_font = Some(Cow::Borrowed(include_bytes!(r"font/Lato-Bold.ttf")));

    klask::run_derived::<Font, _>(settings, |_| {});
}
