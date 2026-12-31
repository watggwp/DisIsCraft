"""Collect declared dependency terms for the Windows builds without copying binaries."""
import csv
import json
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[2]
dest = root / "desktop/target/third-party"
dest.mkdir(parents=True, exist_ok=True)
rows = []
for app in ("core", "desktop", "src-tauri"):
    metadata = subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--manifest-path", str(root / app / "Cargo.toml"),
        "--filter-platform", "x86_64-pc-windows-msvc"])
    # Vendored dependencies have no registry source in Cargo metadata.
    vendor = root / "desktop/vendor"
    external = [p for p in json.loads(metadata)["packages"]
                if p["source"] or vendor in Path(p["manifest_path"]).parents]
    if app == "desktop":
        assert any(p["name"] == "ghast-auth" for p in external)
    for p in external:
        base = Path(p["manifest_path"]).parent
        license_files = sorted(x for x in base.iterdir()
            if x.is_file() and x.name.lower().startswith(("licen", "copying", "notice")))
        if p["name"] == "epaint_default_fonts":
            license_files.extend(sorted((base/"fonts").glob("*.txt")))
        rows.append((app, p["name"], p["version"], p["license"],
                     ", ".join(f.relative_to(base).as_posix() for f in license_files)))
    print(app, len(external), "external packages")
packages = json.loads((root / "package-lock.json").read_text(encoding="utf8"))["packages"]
for name, info in packages.items():
    if name:
        rows.append(("npm", name.removeprefix("node_modules/"), info["version"], info.get("license"), ""))
print("npm", len(packages) - 1, "lockfile entries including optional targets")
with (dest / "dependencies.csv").open("w", newline="", encoding="utf8") as f:
    writer = csv.writer(f)
    writer.writerow(["component", "dependency", "version", "declared", "license files in crate"])
    writer.writerows(sorted(rows))
missing = [r[:3] for r in rows if not r[3]]
if missing:
    raise SystemExit(f"Investigate missing license metadata: {missing}")
print("All external entries declare licenses. Check distribution notices separately.")
