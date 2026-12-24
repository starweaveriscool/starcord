"""Builds dist/Starcord-<version>-windows.zip and dist/SHA256SUMS. The same files always give the same ZIP."""
import hashlib, pathlib, tomllib, zipfile

root = pathlib.Path(__file__).parent
files = ["Install.cmd", "install.ps1", "starcord/plugin.toml", "starcord/plugin.wasm", "README.md", "Commands.md", "LICENSE", "MIT-sdk.txt", "LICENSES-unicode.txt"]
version = tomllib.loads((root / "starcord/plugin.toml").read_text(encoding="utf-8"))["version"]
installer = (root / "install.ps1").read_text(encoding="ascii")
for name in ("plugin.toml", "plugin.wasm"):
    digest = hashlib.sha256((root / "starcord" / name).read_bytes()).hexdigest()
    assert digest in installer, f"install.ps1 does not pin the current {name}: {digest}"
dist = root / "dist"
dist.mkdir(exist_ok=True)
target = dist / f"Starcord-{version}-windows.zip"
with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
    for name in files:
        entry = zipfile.ZipInfo(f"Starcord-{version}/{name}", (2026, 1, 1, 0, 0, 0))
        entry.compress_type = zipfile.ZIP_DEFLATED
        archive.writestr(entry, (root / name).read_bytes())
line = f"{hashlib.sha256(target.read_bytes()).hexdigest()}  {target.name}\n"
(dist / "SHA256SUMS").write_text(line, encoding="ascii", newline="\n")
print(line, end="")
