use xz2::write::XzEncoder;
use xz2::read::XzDecoder;
use std::io::{Read, Write};
use crate::engine::CompressionAlgo;
use anyhow::Result;
pub struct Xz;

impl CompressionAlgo for Xz{
    fn name(&self) -> &'static str {
        "xz"
    }
    fn compress_stream(&self, reader: &mut dyn Read, writer: &mut dyn Write, level: u32) -> Result<()> {
        let mut encoder = XzEncoder::new(writer, level);
        std::io::copy(reader, &mut encoder)?;
        encoder.finish()?;
        Ok(())
    }

    fn decompress_stream(&self, reader: &mut dyn Read, writer: &mut dyn Write) -> Result<()> {
        let mut decoder = XzDecoder::new(reader);
        std::io::copy(&mut decoder, writer)?;
        Ok(())
    }
}