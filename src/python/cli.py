# cli.py
import typer
from pathlib import Path
from rich.console import Console
from typing import Optional

app = typer.Typer(help="SysML to Kubernetes converter")
console = Console()

@app.command()
def k8s2sysml(
    input_path: Path = typer.Argument(..., help="K8s manifests (file or directory)"),
    output: Optional[Path] = typer.Option(None, "-o", "--output", help="Output SysML file"),
    recursive: bool = typer.Option(False, "-r", "--recursive", help="Process recursively"),
    merge: bool = typer.Option(False, "--merge", help="Merge into existing model"),
    trace: bool = typer.Option(False, "--trace", help="Include traceability"),
    strict: bool = typer.Option(False, "--strict", help="Fail on lossy mappings"),
):
    """Convert Kubernetes manifests to SysML."""
    from converters.k8s_to_sysml import convert_k8s_to_sysml
    
    with console.status("Converting..."):
        model = convert_k8s_to_sysml(
            input_path, 
            output,
            merge_existing=merge,
            include_trace=trace
        )
    
    console.print(f"[green]Converted {len(model.members)} packages[/green]")

@app.command()
def sysml2k8s(
    input_file: Path = typer.Argument(..., help="Input SysML file"),
    output: Optional[Path] = typer.Option(None, "-o", "--output", help="Output path"),
    api_version: str = typer.Option("apps/v1", "--api-version", help="K8s API version"),
    format: str = typer.Option("single", "--format", 
        help="Output format: single, directory, kustomize, helm"),
    dry_run: bool = typer.Option(False, "--dry-run", help="Validate only"),
    diff: bool = typer.Option(False, "--diff", help="Show diff from existing"),
):
    """Convert SysML to Kubernetes manifests."""
    from converters.sysml_to_k8s import convert_sysml_to_k8s
    
    if dry_run:
        # Validate only
        resources = convert_sysml_to_k8s(input_file, None, api_version, format)
        console.print(f"[green]Would generate {len(resources)} resources[/green]")
        return
    
    if diff and output and output.exists():
        # Show diff
        ...
    
    resources = convert_sysml_to_k8s(input_file, output, api_version, format)
    console.print(f"[green]Generated {len(resources)} K8s resources[/green]")

if __name__ == "__main__":
    app()
