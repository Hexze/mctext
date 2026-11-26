"""
Build the @hexze/mctext npm package into bindings/wasm/pkg.

The package has two entry points, each a WebAssembly build of bindings/wasm:
    @hexze/mctext          text only: parsing, formatting, JSON (about 0.2 MB)
    @hexze/mctext/render   everything, with fonts, sprites and rendering (about 4.4 MB)

Each entry loads with Node's CommonJS loader under Node and as an ES module with
WebAssembly imports under bundlers. Needs the wasm32-unknown-unknown Rust target
and a wasm-bindgen CLI matching the wasm-bindgen version in Cargo.lock.

Usage:
    python build_npm.py
"""

import json
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

PROJECT_DIR = Path(__file__).parent.parent
WASM_CRATE = PROJECT_DIR / "bindings" / "wasm"
OUTPUT_DIR = WASM_CRATE / "pkg"
BUILT_WASM = PROJECT_DIR / "target" / "wasm32-unknown-unknown" / "release" / "mctext_wasm.wasm"
PACKAGE_NAME = "@hexze/mctext"
OUT_NAME = "mctext"
ENTRIES = {
    ".": ("text", ["--no-default-features"]),
    "./render": ("render", []),
}


def run(*command: str):
    subprocess.run(command, check=True, cwd=PROJECT_DIR)


def workspace_version() -> str:
    manifest = tomllib.loads((PROJECT_DIR / "Cargo.toml").read_text())
    return manifest["workspace"]["package"]["version"]


def locked_wasm_bindgen_version() -> str:
    lock = (PROJECT_DIR / "Cargo.lock").read_text()
    match = re.search(r'name = "wasm-bindgen"\nversion = "([^"]+)"', lock)
    if match is None:
        raise SystemExit("wasm-bindgen is not in Cargo.lock")
    return match.group(1)


def check_wasm_bindgen_cli():
    expected = locked_wasm_bindgen_version()
    installed = subprocess.run(
        ["wasm-bindgen", "--version"], check=True, capture_output=True, text=True
    ).stdout.split()[-1]
    if installed != expected:
        raise SystemExit(f"wasm-bindgen CLI is {installed}, Cargo.lock needs {expected}")


def bindgen(target: str, out_dir: Path):
    run("wasm-bindgen", "--target", target, "--out-dir", str(out_dir), "--out-name", OUT_NAME, str(BUILT_WASM))


def build_entry(directory: str, features: list[str]):
    run("cargo", "build", "--release", "--target", "wasm32-unknown-unknown", "-p", "mctext-wasm", *features)
    destination = OUTPUT_DIR / directory
    bindgen("bundler", destination)
    with tempfile.TemporaryDirectory() as node_dir:
        bindgen("nodejs", Path(node_dir))
        node_wasm = Path(node_dir) / f"{OUT_NAME}_bg.wasm"
        if node_wasm.read_bytes() != (destination / f"{OUT_NAME}_bg.wasm").read_bytes():
            raise SystemExit("node and bundler builds produced different WebAssembly")
        shutil.copy(Path(node_dir) / f"{OUT_NAME}.js", destination / "node.cjs")


def entry_exports(directory: str) -> dict:
    return {
        "types": f"./{directory}/{OUT_NAME}.d.ts",
        "node": f"./{directory}/node.cjs",
        "default": f"./{directory}/{OUT_NAME}.js",
    }


def write_package_json(version: str):
    directories = [directory for directory, _ in ENTRIES.values()]
    package = {
        "name": PACKAGE_NAME,
        "version": version,
        "description": "Minecraft text formatting, parsing, and rendering",
        "license": "MIT",
        "repository": {"type": "git", "url": "https://github.com/hexze/mctext"},
        "keywords": ["minecraft", "chat", "formatting", "font", "text"],
        "main": "./text/node.cjs",
        "module": f"./text/{OUT_NAME}.js",
        "types": f"./text/{OUT_NAME}.d.ts",
        "exports": {path: entry_exports(directory) for path, (directory, _) in ENTRIES.items()},
        "files": directories + ["README.md", "LICENSE"],
        "sideEffects": [f"./{directory}/{OUT_NAME}.js" for directory in directories],
    }
    (OUTPUT_DIR / "package.json").write_text(json.dumps(package, indent=2) + "\n")


def main():
    check_wasm_bindgen_cli()
    shutil.rmtree(OUTPUT_DIR, ignore_errors=True)
    for directory, features in ENTRIES.values():
        build_entry(directory, features)
    for generated in OUTPUT_DIR.glob("*/.gitignore"):
        generated.unlink()
    write_package_json(workspace_version())
    shutil.copy(WASM_CRATE / "README.md", OUTPUT_DIR / "README.md")
    shutil.copy(PROJECT_DIR / "LICENSE", OUTPUT_DIR / "LICENSE")
    print(f"built {PACKAGE_NAME} into {OUTPUT_DIR}")


if __name__ == "__main__":
    main()
