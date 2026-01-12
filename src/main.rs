mod hex_parser;
mod range;
mod regex_gen;

use clap::Parser;
use hex_parser::{parse_hex_color, ColorError};
use range::calculate_range;
use regex_gen::generate_color_regex;

#[derive(Parser)]
#[command(name = "colorre")]
#[command(about = "Generate regex for hex colors with tolerance")]
#[command(version)]
struct Cli {
    /// Hex color (e.g., 92bbff or #92bbff)
    color: String,

    /// Accuracy: allowed variation for each RGB component
    #[arg(short, long, default_value = "0")]
    accuracy: u8,
}

fn run(cli: Cli) -> Result<String, ColorError> {
    let (r, g, b) = parse_hex_color(&cli.color)?;

    let r_range = calculate_range(r, cli.accuracy);
    let g_range = calculate_range(g, cli.accuracy);
    let b_range = calculate_range(b, cli.accuracy);

    let regex = generate_color_regex(r_range, g_range, b_range);

    // Prepend #? to make the hash optional
    Ok(format!("#?{}", regex))
}

fn main() {
    let cli = Cli::parse();

    match run(cli) {
        Ok(regex) => println!("{}", regex),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
