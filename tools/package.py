# Makes what is handed out, in target/package: an installer and a zip, both with the app, the MCP server and the data.
# Usage: python -I tools/package.py    Needs Cargo, cargo-about 0.9 and the .NET SDK, 10 or newer.
import pathlib, shutil, subprocess, tomllib

# The same version as the crate in Cargo.toml.
VPK = ["dotnet", "tool", "exec", "vpk@1.2.161", "--source", "https://api.nuget.org/v3/index.json", "--yes", "--"]
PROGRAMS = ["persona-sr5", "persona-sr5-mcp"]

root = pathlib.Path(__file__).resolve().parent.parent
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
content, out = root / "target/package-content", root / "target/package"
for folder in (content, out):
    shutil.rmtree(folder, ignore_errors=True)

packages = [arg for name in PROGRAMS for arg in ("-p", name)]
subprocess.run(["cargo", "build", "--release", "--locked", *packages], cwd=root, check=True)
shutil.copytree(root / "data", content / "data")
# Fails at a license that about.toml doesn't list. The app looks for the page under this name.
subprocess.run(["cargo", "about", "generate", "--locked", "--workspace", "--fail", "-c", "tools/about.toml",
                "-o", content / "licenses.html", "tools/about.hbs"], cwd=root, check=True)
for file in [root / "LICENSE", *(root / f"target/release/{name}.exe" for name in PROGRAMS)]:
    shutil.copy2(file, content)
subprocess.run([*VPK, "pack", "--packId", "PersonaSR5", "--packTitle", "Persona SR5", "--packVersion", version,
                "--packAuthors", "Pascal Hofstee", "--runtime", "win-x64", "--packDir", content,
                "--mainExe", "persona-sr5.exe", "--icon", root / "crates/persona-sr5/assets/icon.ico",
                "--shortcuts", "Desktop,StartMenuRoot", "--outputDir", out], cwd=root, check=True)
