//! CLI tool to convert SysML models to YAML format
//!
//! Usage:
//!   sysml2yaml <input> [-o output.yaml]
//!   sysml2yaml --help
//!
//! Supported input formats:
//!   - .sysml - SysML v2 textual notation (parsed via syster)
//!   - .kerml - KerML textual notation (parsed via syster)
//!   - .xmi   - XMI interchange format
//!   - .json, .jsonld - JSON-LD format
//!   - .kpar  - KPAR archive format
//!   - .yaml, .yml - YAML format (for validation/reformatting)

use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use sysml_yaml::{Converter, ConverterConfig};
use syster::ide::AnalysisHost;
use syster::interchange::{model_from_symbols, JsonLd, Kpar, ModelFormat, Xmi};

#[derive(Parser, Debug)]
#[command(name = "sysml2yaml")]
#[command(author, version, about = "Convert SysML models to YAML format")]
struct Args {
    /// Input file (SysML, KerML, XMI, JSON-LD, KPAR, or YAML)
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output YAML file (default: stdout)
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<PathBuf>,

    /// Validate model before conversion
    #[arg(long)]
    validate: bool,

    /// Strict mode - fail on warnings
    #[arg(long)]
    strict: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Configure converter
    let config = ConverterConfig::new()
        .pretty(true)
        .validate(args.validate)
        .strict(args.strict);
    let converter = Converter::with_config(config);

    // Read and parse input based on format
    let model = load_model(&args.input, &converter)?;

    // Convert to YAML
    let yaml_output = converter
        .to_yaml(&model)
        .context("Failed to serialize model to YAML")?;

    // Write output
    if let Some(output_path) = args.output {
        fs::write(&output_path, &yaml_output)
            .with_context(|| format!("Failed to write output file: {:?}", output_path))?;
        eprintln!("Wrote YAML output to {:?}", output_path);
    } else {
        io::stdout()
            .write_all(yaml_output.as_bytes())
            .context("Failed to write to stdout")?;
    }

    Ok(())
}

fn load_model(path: &PathBuf, converter: &Converter) -> Result<syster::interchange::Model> {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    let content = fs::read(path)
        .with_context(|| format!("Failed to read input file: {:?}", path))?;

    match extension {
        // SysML/KerML text files - parse using syster
        "sysml" | "kerml" => {
            let content_str = String::from_utf8(content)
                .context("Invalid UTF-8 in SysML/KerML file")?;
            parse_sysml_text(&content_str, path)
                .context("Failed to parse SysML/KerML file")
        }
        // Interchange formats
        "xmi" => {
            Xmi.read(&content)
                .map_err(|e| anyhow::anyhow!("Failed to parse XMI file: {}", e))
        }
        "jsonld" | "json" => {
            JsonLd.read(&content)
                .map_err(|e| anyhow::anyhow!("Failed to parse JSON-LD file: {}", e))
        }
        "kpar" => {
            Kpar.read(&content)
                .map_err(|e| anyhow::anyhow!("Failed to parse KPAR file: {}", e))
        }
        "yaml" | "yml" => {
            // YAML input - use our converter
            let content_str = String::from_utf8(content)
                .context("Invalid UTF-8 in YAML file")?;
            converter.from_yaml(&content_str)
                .context("Failed to parse YAML file")
        }
        _ => {
            anyhow::bail!(
                "Unsupported input format: {:?}. Supported: .sysml, .kerml, .xmi, .json, .jsonld, .kpar, .yaml, .yml",
                extension
            )
        }
    }
}

/// Parse SysML/KerML text content using syster's parser and convert to interchange Model
fn parse_sysml_text(content: &str, path: &PathBuf) -> Result<syster::interchange::Model> {
    // Create an analysis host for semantic analysis
    let mut host = AnalysisHost::new();
    
    // Convert path to a string for the host
    let file_path = path.to_string_lossy();
    
    // Set the file content in the analysis host - this returns parse errors
    let parse_errors = host.set_file_content(&file_path, content);
    
    // Check for parse errors
    if !parse_errors.is_empty() {
        let error_messages: Vec<String> = parse_errors
            .iter()
            .map(|e| format!("{:?}", e))
            .collect();
        anyhow::bail!("Parse errors:\n{}", error_messages.join("\n"));
    }
    
    // Get the analysis snapshot
    let analysis = host.analysis();
    
    // Get the symbol index and extract all symbols
    let symbol_index = analysis.symbol_index();
    let symbols: Vec<_> = symbol_index.all_symbols().cloned().collect();
    
    // Check if we got any symbols
    if symbols.is_empty() {
        eprintln!("Warning: No symbols found in {:?}", path);
    }
    
    // Convert symbols to interchange Model
    let model = model_from_symbols(&symbols);
    
    eprintln!(
        "Parsed {:?}: {} elements, {} relationships",
        path,
        model.elements.len(),
        model.relationships.len()
    );
    
    Ok(model)
}
