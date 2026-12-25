use std::{
    fs::{self, read_dir}, io::{BufRead, BufReader, Write}, net::{TcpListener, TcpStream}, path::PathBuf
};

use bhebsite::{generator::generator::generate, threadpool::ThreadPool};
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[command{subcommand}]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Build {
        file_name: PathBuf,
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Build { file_name }) => generate(&file_name).unwrap(),
        None => {
            let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
            let pool = ThreadPool::new(5);
            for stream in listener.incoming() {
                pool.execute(|| handle_connection(stream.unwrap()));
            }
        }
    }
}

// The entire server btw
fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);

    let request_line = buf_reader.lines().next().unwrap().unwrap();
    let mut name = request_line
        .split_whitespace()
        .nth(1).unwrap()
        .trim_start_matches("/");

    if name.is_empty() {
        name = "index";
    }

    let files: Vec<String> = read_dir("rendered")
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_str().unwrap().into())
        .collect();

    let (status_line, filename) = if files.contains(&format!("{name}.html")) {
        let mut out = PathBuf::from("rendered");
        out.push(name);
        out.set_extension("html");
        ("HTTP/1.1 200 OK", out)
    } else {
        ("HTTP/1.1 404 NOT FOUND", PathBuf::from("rendered/404.html"))
    };

    let contents = fs::read_to_string(filename).unwrap();
    let length = contents.len();

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    stream.write_all(response.as_bytes()).unwrap();
}
