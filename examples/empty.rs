#[cfg(feature = "clap3")]
extern crate clap3 as clap;
#[cfg(feature = "clap4")]
extern crate clap4 as clap;
use clap::Parser;
use klask::Settings;

#[derive(Debug, Parser)]
struct Opts {
    #[clap(long)]
    opt1: Option<String>,
    #[clap(long)]
    opt2: Option<String>,
}

fn main() {
    klask::run_derived::<Opts, _>(Settings::default(), |opt| println!("{:?}", opt));
}
