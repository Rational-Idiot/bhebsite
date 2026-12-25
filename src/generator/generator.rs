use core::fmt;
use std::{fs::{self}, io::{self}, path::{Path, PathBuf}};

use comrak::{Options, markdown_to_html};
use serde::Deserialize;

// Ripped straight from GingerBill
#[derive(Deserialize)]
struct Archetype {
    title: String,
    description: Option<String>,
    slug: String,
    author: String, 
    date: String,
    categories: Vec<String>,
    tags: Vec<String>,
}

#[derive(Debug)]
enum ParseError {
    EmptyTitle,
    InvalidDateFormat,
    InvalidDate,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::EmptyTitle => write!(f, "The Article has no Title"),
            ParseError::InvalidDateFormat => write!(f, "Date should be in DD-MM-YYYY Format"),
            ParseError::InvalidDate => write!(f, "Check the bounds of day, month and year"),
        }
    }
}

fn parse_archetype(file: &String) -> Result<(Archetype, String), ParseError> {
    let raw = file.split("---").nth(1).expect("No Archtype Found");
    let contents = file.split("---").nth(2).expect("No Damn Article");
    let mut arch: Archetype = serde_json::from_str(raw).unwrap();

    if arch.title.is_empty() { 
        return Err(ParseError::EmptyTitle); 
    }

    if arch.slug.is_empty() {
        arch.slug = arch.title.to_lowercase().replace(" ", "-");
    }

    if arch.author.is_empty() {
        arch.author = String::from("Aryan Pandey");
    }

    validate_date(&arch.date)?;

    //Now make actual html

    Ok((arch, contents.into()))
}

fn validate_date(date: &String) -> Result<(), ParseError> {
    if date.len() != 10 || date.as_bytes()[2] != b'-' || date.as_bytes()[5] != b'-' {
        return Err(ParseError::InvalidDateFormat);
    }
    let sections = date.split("-");
    for (i, s) in sections.enumerate() {
        match i {
            0 => {
                let day: u8 = s.parse().unwrap();
                if !(day > 0 && day <= 31) {
                    return Err(ParseError::InvalidDate)
                }
            }

            1 => {
                let month: u8 = s.parse().unwrap();
                if !(month > 0 && month <= 12) {
                    return Err(ParseError::InvalidDate)
                }
            }

            2 => {
                let year: u16 = s.parse().unwrap();
                if !(year >= 2026) {
                    return Err(ParseError::InvalidDate)
                }
            }

            _ => eprintln!("How did that even get here")
        }
    } 

    Ok(())
}

pub fn generate(input: &PathBuf) -> io::Result<()> {
   let contents = fs::read_to_string(input)?; 
   let (arch, contents) = parse_archetype(&contents).unwrap();
   let html = markdown_to_html(&contents, &Options::default());

   let name = input.file_name().ok_or_else(|| 
       io::Error::new(io::ErrorKind::InvalidInput, "input path has no filename")
       )?;

   let output = Path::new("rendered")
       .join(name)
       .with_extension("html");

   fs::write(&output, html)?;
   println!("Generated the file in {}", output.as_os_str().to_str().unwrap());
   Ok(())
}
