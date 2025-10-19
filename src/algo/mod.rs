use crate::engine::CompressionAlgo;
use anyhow::{bail,Result};

pub mod gzip;
pub mod xz;

pub fn get_algo(name: &str) -> Result<Box<dyn CompressionAlgo>> {
    match name.to_lowercase().as_str() {
        "gzip" => Ok(Box::new(gzip::Gzip)),
        "xz" => Ok(Box::new(xz::Xz)),
        _ => bail!("Unknown compression algorithm: {}", name),
    }
}