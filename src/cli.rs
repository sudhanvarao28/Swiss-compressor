use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author,version,about)]
pub struct Cli{
    /// Compress the input file
    #[arg(short = 'c', long = "compress", help = "Compress the input file")]
    pub compress: bool,
    /// Decompress the input file
    #[arg(short = 'x', long = "decompress", help = "Decompress the input file")]
    pub decompress: bool,   
    /// Transform the input file (custom operation)
    #[arg(short = 't', long = "transform", help = "Transform the input file")]
    pub transform: bool,
    /// Compression algorithm to use (default: gzip)
    #[arg(
        short = 'a',
        long = "algo",
        value_name = "ALGORITHM",
        help = "Compression algorithm (e.g., gzip, zstd, lz4)",
        default_value = "gzip"
    )]
    pub compress_algo: Option<String>,

    /// Path to the input file
    #[arg(
        short = 'i',
        long = "input",
        value_name = "FILE",
        help = "Path to the input file",
        required = true
    )]
    pub input_file: Option<PathBuf>,

    /// Path for the output file
    #[arg(
        short = 'o',
        long = "output",
        value_name = "OUTPUT",
        help = "Path for the output file (default: auto-generated)"
    )]
    pub output_file: Option<PathBuf>,

    #[arg(
        short = 'l',
        long = "level",
        value_name = "LEVEL",
        help = "Level of Compression"
    )]
    pub level: u32,
}
