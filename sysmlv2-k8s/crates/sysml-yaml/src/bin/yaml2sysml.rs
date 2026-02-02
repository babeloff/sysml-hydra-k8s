//! CLI tool to convert YAML models to SysML interchange formats
//!
//! Usage:
//!   yaml2sysml <input.yaml> [-o output] [-f format]
//!   yaml2sysml --help
//!
//! Supported output formats:
//!   - xmi     - XMI interchange format (default)
//!   - jsonld  - JSON-LD format
//!   - kpar    - KPAR archive format

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use sysml_yaml::{Converter, ConverterConfig};
use syster::interchange::{JsonLd, Kpar, ModelFormat, Xmi};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Xmi,
    JsonLd,
    Kpar,
}

#[derive(Parser, Debug)]
#[command(name = "yaml2sysml")]
#[command(author, version, about = "Convert YAML models to SysML interchange formats")]
struct Args {
    /// Input YAML file (use '-' for stdin)
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output file (default: stdout, except for KPAR which requires a file)
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<PathBuf>,

    /// Output format
    #[arg(short, long, value_enum, default_value = "xmi")]
    format: OutputFormat,

    /// Validate input before conversion
    #[arg(long)]
    validate: bool,

    /// Strict mode - fail on warnings
    #[arg(long)]
    strict: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // KPAR requires output file
    if matches!(args.format, OutputFormat::Kpar) && args.output.is_none() {
        anyhow::bail!("KPAR format requires an output file (-o <file.kpar>)");
    }

    // Configure converter
    let config = ConverterConfig::new()
        .validate(args.validate)
        .strict(args.strict);
    let converter = Converter::with_config(config);

    // Read YAML input
    let input_content = if args.input.to_string_lossy() == "-" {
        let mut buffer = String::new();
        io::stdin()
            .read_to_string(&mut buffer)
            .context("Failed to read from stdin")?;
        buffer
    } else {
        fs::read_to_string(&args.input)
            .with_context(|| format!("Failed to read input file: {:?}", args.input))?
    };

    // Parse YAML to Model
    let model = converter
        .from_yaml(&input_content)
        .context("Failed to parse YAML input")?;

    // Convert to output format
    match args.format {
        OutputFormat::Xmi => {
            let xmi_output = Xmi.write(&model)
                .map_err(|e| anyhow::anyhow!("Failed to serialize to XMI: {}", e))?;
            write_output(&args.output, &xmi_output)?;
        }
        OutputFormat::JsonLd => {
            let json_output = JsonLd.write(&model)
                .map_err(|e| anyhow::anyhow!("Failed to serialize to JSON-LD: {}", e))?;
            write_output(&args.output, &json_output)?;
        }
        OutputFormat::Kpar => {
            let output_path = args.output.as_ref().unwrap();
            let kpar_bytes = Kpar.write(&model)
                .map_err(|e| anyhow::anyhow!("Failed to serialize to KPAR: {}", e))?;
            fs::write(output_path, &kpar_bytes)
                .with_context(|| format!("Failed to write KPAR file: {:?}", output_path))?;
            eprintln!("Wrote KPAR output to {:?}", output_path);
        }
    }

    Ok(())
}

fn write_output(path: &Option<PathBuf>, content: &[u8]) -> Result<()> {
    if let Some(output_path) = path {
        fs::write(output_path, content)
            .with_context(|| format!("Failed to write output file: {:?}", output_path))?;
        eprintln!("Wrote output to {:?}", output_path);
    } else {
        io::stdout()
            .write_all(content)
            .context("Failed to write to stdout")?;
    }
    Ok(())
}
