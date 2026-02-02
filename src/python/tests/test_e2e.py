# tests/test_e2e.py
import subprocess
import pytest
from pathlib import Path

def test_generated_manifests_valid():
    """Test that generated manifests pass kubectl validation."""
    output_dir = Path("test_output")
    convert_sysml_to_k8s(
        Path("tests/fixtures/sample.sysml"),
        output_dir,
        format="directory"
    )
    
    for manifest in output_dir.glob("**/*.yaml"):
        result = subprocess.run(
            ["kubectl", "apply", "--dry-run=client", "-f", str(manifest)],
            capture_output=True,
            text=True
        )
        assert result.returncode == 0, f"Invalid manifest: {manifest}\n{result.stderr}"
