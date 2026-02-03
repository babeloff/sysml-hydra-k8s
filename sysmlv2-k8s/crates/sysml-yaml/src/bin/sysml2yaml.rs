//! CLI tool to convert SysML models to YAML format
//!
//! Usage:
//!   sysml2yaml <input> [-o output.yaml]
//!   sysml2yaml --mode ast <input> [-o output.yaml]
//!   sysml2yaml --help
//!
//! Supported input formats:
//!   - .sysml - SysML v2 textual notation (parsed via syster)
//!   - .kerml - KerML textual notation (parsed via syster)
//!   - .xmi   - XMI interchange format (model mode only)
//!   - .json, .jsonld - JSON-LD format (model mode only)
//!   - .kpar  - KPAR archive format (model mode only)
//!   - .yaml, .yml - YAML format (for validation/reformatting, model mode only)

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use sysml_yaml::{AstConverter, AstConverterConfig, Converter, ConverterConfig};
use syster::ide::AnalysisHost;
use syster::interchange::{model_from_symbols, JsonLd, Kpar, ModelFormat, Xmi};

/// Conversion mode - determines the internal representation used
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ConversionMode {
    /// Use interchange Model (graph-based semantic representation)
    /// Best for: format interoperability, semantic analysis, tool integration
    Model,
    /// Use normalized AST (tree-based syntax representation)
    /// Best for: source fidelity, round-tripping, preserving spans/comments
    Ast,
}

impl Default for ConversionMode {
    fn default() -> Self {
        ConversionMode::Model
    }
}

#[derive(Parser, Debug)]
#[command(name = "sysml2yaml")]
#[command(author, version, about = "Convert SysML models to YAML format")]
#[command(after_help = r#"MODES:
  model   Graph-based semantic representation (default)
          - Supports all input formats (.sysml, .kerml, .xmi, .jsonld, .kpar, .yaml)
          - Loses source location information
          - Best for format interoperability and tool integration

  ast     Tree-based syntax representation  
          - Only supports .sysml and .kerml input
          - Preserves source locations (line/column spans)
          - Best for round-tripping and IDE tooling

EXAMPLES:
  sysml2yaml model.sysml -o model.yaml           # Default model mode
  sysml2yaml --mode ast model.sysml -o ast.yaml  # AST mode with spans
  sysml2yaml model.xmi -o model.yaml             # Convert XMI to YAML"#)]
struct Args {
    /// Input file (SysML, KerML, XMI, JSON-LD, KPAR, or YAML)
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output YAML file (default: stdout)
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<PathBuf>,

    /// Conversion mode: 'model' (semantic graph) or 'ast' (syntax tree with spans)
    #[arg(short, long, value_enum, default_value = "model")]
    mode: ConversionMode,

    /// Validate model before conversion (model mode only)
    #[arg(long)]
    validate: bool,

    /// Strict mode - fail on warnings
    #[arg(long)]
    strict: bool,

    /// Include source location spans in output (ast mode only, default: true)
    #[arg(long, default_value = "true")]
    include_spans: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    match args.mode {
        ConversionMode::Model => run_model_mode(&args),
        ConversionMode::Ast => run_ast_mode(&args),
    }
}

/// Run conversion using interchange Model (semantic graph representation)
fn run_model_mode(args: &Args) -> Result<()> {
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
    write_output(&yaml_output, &args.output, "model")?;

    Ok(())
}

/// Run conversion using normalized AST (syntax tree with source spans)
fn run_ast_mode(args: &Args) -> Result<()> {
    // Check that input is a SysML/KerML file
    let extension = args
        .input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    if !matches!(extension, "sysml" | "kerml") {
        anyhow::bail!(
            "AST mode only supports .sysml and .kerml files, got: .{}
Use --mode model for other formats (.xmi, .jsonld, .kpar, .yaml)",
            extension
        );
    }

    // Configure AST converter
    let config = AstConverterConfig::new()
        .include_spans(args.include_spans)
        .pretty(true);
    let converter = AstConverter::with_config(config);

    // Parse and convert
    let ast = converter
        .parse_file(&args.input)
        .context("Failed to parse SysML/KerML file")?;

    let yaml_output = converter
        .to_yaml(&ast)
        .context("Failed to serialize AST to YAML")?;

    // Write output
    write_output(&yaml_output, &args.output, "AST")?;

    Ok(())
}

/// Write YAML output to file or stdout
fn write_output(yaml: &str, output_path: &Option<PathBuf>, mode_name: &str) -> Result<()> {
    if let Some(path) = output_path {
        fs::write(path, yaml)
            .with_context(|| format!("Failed to write output file: {:?}", path))?;
        eprintln!("Wrote {} YAML to {:?}", mode_name, path);
    } else {
        io::stdout()
            .write_all(yaml.as_bytes())
            .context("Failed to write to stdout")?;
    }
    Ok(())
}

/// Load a model from various input formats (model mode only)
fn load_model(path: &PathBuf, converter: &Converter) -> Result<syster::interchange::Model> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    let content =
        fs::read(path).with_context(|| format!("Failed to read input file: {:?}", path))?;

    match extension {
        // SysML/KerML text files - parse using syster
        "sysml" | "kerml" => {
            let content_str =
                String::from_utf8(content).context("Invalid UTF-8 in SysML/KerML file")?;
            parse_sysml_text(&content_str, path).context("Failed to parse SysML/KerML file")
        }
        // Interchange formats
        "xmi" => Xmi
            .read(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse XMI file: {}", e)),
        "jsonld" | "json" => JsonLd
            .read(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse JSON-LD file: {}", e)),
        "kpar" => Kpar
            .read(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse KPAR file: {}", e)),
        "yaml" | "yml" => {
            // YAML input - use our converter
            let content_str =
                String::from_utf8(content).context("Invalid UTF-8 in YAML file")?;
            converter
                .from_yaml(&content_str)
                .context("Failed to parse YAML file")
        }
        _ => {
            anyhow::bail!(
                "Unsupported input format: .{}
Supported formats: .sysml, .kerml, .xmi, .json, .jsonld, .kpar, .yaml, .yml",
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
        let error_messages: Vec<String> = parse_errors.iter().map(|e| format!("{:?}", e)).collect();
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
