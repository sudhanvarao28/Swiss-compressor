use clap::Parser;
pub mod cli;
pub mod engine;
pub mod algo;

fn main() -> anyhow::Result<()> {
    let cli_instance = cli::Cli::parse();
    dbg!(&cli_instance);
    // let operation = cli_instance.operation.as_ref().expect("Unable to get Operation");
    // let operation = match operation.as_str() {
    //     "compress" | "c" => Operation::Compress,
    //     "decompress" | "d" => Operation::Decompress,
    //     "transform" | "t" => Operation::Transform,
    //     other => anyhow::bail!("Unknown operation: {}", other),
    // };
    
    let algo_name = cli_instance.compress_algo.as_ref().expect("Compression Algo required");
    

    let algorithm = algo::get_algo(&algo_name)?;

    let input = cli_instance.input_file.as_ref().expect("input file required");
    let output = cli_instance.output_file.as_ref().expect("output file required");

    let level = cli_instance.level;

    engine::run_compression_stream(algorithm, input,std::path::Path::new(output),
                                    (cli_instance.compress,cli_instance.decompress,
                                        cli_instance.transform), level)?;
    Ok(())
    
    
}
