use anyhow::Result;
use crate::engine::CompressionAlgo;
use flate2::{write::GzEncoder, read::GzDecoder, Compression};
use std::io::{Read, Write};

pub struct Gzip;

impl CompressionAlgo for Gzip {
    fn name(&self) -> &'static str {
        "gzip"
    }

    fn compress_stream(&self, reader: &mut dyn Read, writer: &mut dyn Write, level: u32) -> Result<()> {
        let level = Compression::new(level);
        let mut encoder = GzEncoder::new(writer, level);
        std::io::copy(reader, &mut encoder)?;
        encoder.finish()?;
        Ok(())
    }

    fn decompress_stream(&self, reader: &mut dyn Read, writer: &mut dyn Write) -> Result<()> {
        let mut decoder = GzDecoder::new(reader);
        std::io::copy(&mut decoder, writer)?;
        Ok(())
    }
}