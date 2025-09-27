use anyhow::Result;
use crate::engine::CompressionAlgo;
use flate2::{write::GzEncoder, write::GzDecoder, Compression};
use std::io::prelude::*;

pub struct Gzip;

impl CompressionAlgo for Gzip{
    fn name(&self)-> &'static str{
        "gzip"
    }
    fn compress(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&data)?;
        Ok(encoder.finish()?)
    }
    fn decompress(&self, data:&[u8]) -> Result<Vec<u8>> {
        let mut decoder = GzDecoder::new(Vec::new());
        decoder.write_all(data)?;
        Ok(decoder.finish()?)
    }
}