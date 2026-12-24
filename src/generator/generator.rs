use std::{fs::{self}, io::{self}, path::{Path, PathBuf}};

use comrak::{Options, markdown_to_html};

pub fn generate(input: &PathBuf) -> io::Result<()> {
   let contents = fs::read_to_string(input)?; 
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
