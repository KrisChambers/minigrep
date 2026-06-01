use std::{path::PathBuf};
use clap::Parser;
use std::fs;
use minigrep::{search, format_search_match};
use std::env;

#[derive(Parser)]
#[command(version,about, long_about=None)]
struct Cli {
    #[arg(value_name="REGEXP",help="Regexp to search")]
    regexp: String,

    #[arg(value_name="FILE", help="File path")]
    file_path: PathBuf
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    // let args : Vec<String> = env::args().collect();
    let cli = Cli::parse();
    let contents = fs::read_to_string(cli.file_path)?;
    let pattern = cli.regexp;


    let mut result = search(&pattern, contents);
    let result = format_search_match(&pattern, &mut result);

    pretty_print(&result);

    Ok(())
}

fn pretty_print(output: &Vec<String>) {
    output.iter().for_each(|x| {
        println!("{x}");
    })
}

