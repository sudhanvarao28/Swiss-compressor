use anyhow::{Ok, Result};
use std::path::Path;
use std::fs;
use std::time::{Instant};
use clap::ValueEnum;

#[derive(Debug, Clone, PartialEq, Eq, ValueEnum)]
pub enum Operation{
    Compress,
    Decompress,
    Transform
}
pub trait CompressionAlgo{
    fn name(&self) -> &'static str;
    fn compress(&self, data: &[u8]) -> Result<Vec<u8>>;
    fn decompress(&self, data:&[u8]) -> Result<Vec<u8>>;
}

pub fn run_compression(
    algo: Box<dyn CompressionAlgo>,
    input_path:&Path,
    output_path:&Path,
    op: Operation
) -> Result<()> {
    let data = fs::read(input_path)?;
    let start = Instant::now();
    

    let result = match op {
        Operation::Compress => algo.compress(&data)?,
        Operation::Decompress => algo.decompress(&data)?,
        Operation::Transform => {
            // TODO: decide what transform means
            anyhow::bail!("Transform not implemented yet")
        }
    };  

    let duration = start.elapsed();

    println!("=== Metrics ===");
    println!("Algorithm     : {}", algo.name());
    println!("Operation     : {:?}", op);
    println!("Input size    : {} bytes", data.len());
    println!("Output size   : {} bytes", result.len());
    if op == Operation::Compress {
        let ratio = data.len() as f64 / result.len() as f64;
        println!("Compression ratio : {:.2}", ratio);
    }
    println!("Time taken    : {:?}", duration);
    println!("================");

    fs::write(output_path, &result)?;

    Ok(())
}

