#[cfg(feature = "clap3")]
extern crate clap3 as clap;
#[cfg(feature = "clap4")]
extern crate clap4 as clap;
use clap::{Arg, Command};
use klask::Settings;

fn main() {
    let app = Command::new("Example").arg(Arg::new("debug").short('d'));
    klask::run_app(app, Settings::default(), |matches| {
        println!("{}", matches.contains_id("debug"))
    });
}
