use clap::{Parser, value_parser};


#[derive(Parser)]
#[clap(author, version, about)]
pub struct Cli {
    /// Day to run [1-25]
    #[arg(value_parser=value_parser!(u8).range(1..=25))]
    pub day: u8,

    /// Part to run [1-2]
    #[arg(value_parser=value_parser!(u8).range(1..=2))]
    pub part: u8,

    /// Whether to use example
    #[arg(short)]
    pub example: bool
}


pub fn parse() -> Cli {
    Cli::parse()
}