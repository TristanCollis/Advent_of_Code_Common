use std;

// use derive_more::{Debug, Display, From};

pub mod arg;

pub type Error = Box<dyn std::error::Error>;

pub type Result<T> = std::result::Result<T, Error>;


pub fn parse_file(path: &dyn AsRef<std::path::Path>) -> Result<Vec<String>> {
    Ok(std::fs::read_to_string(path)?
        .split("\n")
        .filter_map(
            |elem| {
                match elem.trim() {
                    "" => None,
                    s => Some(s.into())
                }
            }
        )
        .collect())
}


pub enum PART {
    Part1,
    Part2
}
impl TryFrom<u8> for PART {
    type Error = Error;

    fn try_from(value: u8) -> std::result::Result<Self, Self::Error> {
        match value {
            n if n == 1 => Ok(PART::Part1),
            n if n == 2 => Ok(PART::Part2),
            _ => Err("Unable to convert from u8 to PART".into())
        }
    }
}