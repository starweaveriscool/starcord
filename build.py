"""Builds starcord/plugin.wasm without local paths in it, then updates the hashes in install.ps1 and README.md."""
import hashlib, os, pathlib, re, subprocess

root = pathlib.Path(__file__).resolve().parent
crate = root / "starcord"
cargo_home = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", crate / "target"))
env = dict(os.environ, CARGO_TARGET_DIR=str(target))
env["CARGO_ENCODED_RUSTFLAGS"] = f"--remap-path-prefix={cargo_home / 'registry' / 'src'}=crates"
subprocess.run(["cargo", "build", "--locked", "--release", "--target", "wasm32-wasip2"], cwd=crate, env=env, check=True)
wasm = (target / "wasm32-wasip2/release/starcord.wasm").read_bytes()
for private in {str(pathlib.Path.home()), str(cargo_home), str(root)}:
    for form in (private, private.replace("\\", "/")):
        assert form.encode() not in wasm, "the build contains a local path"
(crate / "plugin.wasm").write_bytes(wasm)

installer = (root / "install.ps1").read_bytes()
readme = (root / "README.md").read_bytes()
for name in ("plugin.toml", "plugin.wasm"):
    digest = hashlib.sha256((crate / name).read_bytes()).hexdigest()
    dotted = re.escape(name).encode()
    installer, a = re.subn(rb"('" + dotted + rb"' = ')[0-9a-f]{64}", rb"\g<1>" + digest.encode(), installer)
    readme, b = re.subn(rb"[0-9a-f]{64}(  starcord/" + dotted + rb")", digest.encode() + rb"\1", readme)
    assert a == b == 1, name
    print(digest, name)
(root / "install.ps1").write_bytes(installer)
(root / "README.md").write_bytes(readme)
