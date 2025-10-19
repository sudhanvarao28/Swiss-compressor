use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::time::Instant;
use clap::ValueEnum;
use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};

pub trait CompressionAlgo {
    fn name(&self) -> &'static str;
    fn compress_stream(&self, reader: &mut dyn Read, writer: &mut dyn Write, level:u32) -> Result<()>;
    fn decompress_stream(&self, reader: &mut dyn Read, writer: &mut dyn Write) -> Result<()>;
}

#[derive(ValueEnum, Debug, Clone, Copy)]
pub enum Operation {
    Compress,
    Decompress,
    Transform,
}

pub fn run_compression_stream(
    algo: Box<dyn CompressionAlgo>,
    input_path: &Path,
    output_path: &Path,
    op: (bool, bool, bool),
    level: u32
) -> Result<()> {
    let infile = File::open(input_path)?;
    let metadata = infile.metadata()?;
    let total_size = metadata.len();

    let mut reader = BufReader::new(infile);
    let outfile = File::create(output_path)?;
    let mut writer = BufWriter::new(outfile);

    let pb = ProgressBar::new(total_size);
    pb.set_style(
        ProgressStyle::with_template(
            "[{elapsed_precise}] {bar:40.cyan/blue} {bytes}/{total_bytes} ({eta})",
        )?
        .progress_chars("=> "),
    );

    let start = Instant::now();

    match op {
        (true, false, false) => {
            let mut reader = pb.wrap_read(reader);
            algo.compress_stream(&mut reader, &mut writer, level)?;
        }
        (false, true, false) => {
            let mut writer = pb.wrap_write(writer);
            algo.decompress_stream(&mut reader, &mut writer)?;
        }
        (false, false, true) => {
            let mut reader = pb.wrap_read(reader);
            algo.compress_stream(&mut reader, &mut writer, level)?;
        }
        _ => anyhow::bail!("Invalid operation: please specify exactly one of --compress (-c), --decompress (-x), or --transform (-t)"),
    }

    pb.finish_with_message("✓ Done!");

    let duration = start.elapsed();
    let output_metadata = std::fs::metadata(output_path)?;
    let output_size = output_metadata.len();

    // Safe calculation for both compression and decompression
    let change_percent = if total_size > 0 {
        ((output_size as f64 / total_size as f64) - 1.0) * 100.0
    } else {
        0.0
    };

    // Human-readable description
    let change_desc = if change_percent < 0.0 {
        "smaller (compression)"
    } else if change_percent > 0.0 {
        "larger (decompression)"
    } else {
        "no change"
    };

    // Speed in MB/s
    let speed_mbps = if duration.as_secs_f64() > 0.0 {
        (total_size as f64 / (1024.0 * 1024.0)) / duration.as_secs_f64()
    } else {
        0.0
    };

    println!("\n=== Compression Metrics ===");
    println!("Algorithm        : {}", algo.name());
    println!("Input size       : {} bytes", total_size);
    println!("Output size      : {} bytes", output_size);
    println!("Size change      : {:+.2}% ({})", change_percent, change_desc);
    println!("Time taken       : {:.2}s", duration.as_secs_f64());
    println!("Speed            : {:.2} MB/s", speed_mbps);
    println!("===========================");
    Ok(())
}