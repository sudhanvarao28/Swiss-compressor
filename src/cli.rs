use clap::Parser;
use std::path::PathBuf;

use crate::engine::Operation;

#[derive(Parser, Debug)]
#[command(author,version,about)]
pub struct Cli{
    #[arg(short = 'o', long, value_enum)]
    pub operation:Operation,
    #[arg(short = 'c',long)]
    pub compress_algo:Option<String>,
    #[arg(short = 'i',long)]
    pub input_file:Option<PathBuf>,
    #[arg(short = 'p',long)]
    pub output_file:Option<String>
}