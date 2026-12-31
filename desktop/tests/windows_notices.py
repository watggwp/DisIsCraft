"""Assemble local license texts for the Windows x64 runtime dependency graph."""
import json
from pathlib import Path
import subprocess

desktop = Path(__file__).resolve().parents[1]
target = "x86_64-pc-windows-msvc"
# These published crates do not include the repository's license at crate root.
# Tie extra notices to the revisions in the crates' .cargo_vcs_info.json.
egui = ("1669e52a7ccfc3489c1b0999b9ed48894a0b3887", "egui-MIT.txt")
supplements = dict.fromkeys(("ecolor", "eframe", "egui", "egui-winit", "egui_glow",
                             "emath", "epaint", "epaint_default_fonts"), egui)
supplements["profiling"] = ("8271551172eb6fa4cba47369aedd93790c623df9", "profiling-MIT.txt")
supplements["clipboard-win"] = ("f5c82a7986ab40b61fc11969cdc10a243e73c175", "clipboard-win-BSL.txt")


def cargo(command, *args):
    return subprocess.check_output(["cargo", command, "--locked", *args],
                                   cwd=desktop).decode("utf8")


def collect(package):
    name = package["name"]
    base = Path(package["manifest_path"]).parent
    files = sorted(f for f in base.iterdir()
                   if f.is_file() and f.name.lower().startswith(("licen", "copying", "notice")))
    if name in supplements:
        revision, source = supplements[name]
        vcs = json.loads((base / ".cargo_vcs_info.json").read_text(encoding="utf8"))
        if vcs["git"]["sha1"] != revision:
            raise ValueError(f"{name} changed revision. Recheck its license before packaging.")
        files.append(desktop / "licenses" / source)
    if name == "epaint_default_fonts":
        fonts = sorted((base / "fonts").glob("*.txt"))
        if len(fonts) < 4:
            raise ValueError("Missing bundled font terms")
        files.extend(fonts)
    if not files or not any(f.stat().st_size > 400 for f in files):
        raise ValueError(f"No full license text found for {name}")
    return files


def main():
    meta = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", target))
    tree = cargo("tree", "--target", target, "--edges", "normal", "--prefix", "none",
                 "--format", "{p}")
    required = {tuple(line.split()[:2]) for line in tree.splitlines()
                if line.split()[0] not in ("disiscraft-native", "disiscraft")}
    packages = {(p["name"], "v"+p["version"]): p for p in meta["packages"]}
    texts = {}
    manifest = ["DisIsCraft | Windows x64 | Third-party notices", "",
                "The DisIsCraft license applies only to the owner's own work.",
                "Each third-party component retains its own terms.", ""]

    def include(path):
        text = path.read_text(encoding="utf-8-sig").strip()
        if not text or "\x00" in text:
            raise ValueError(f"Invalid notice in {path.name}")
        return texts.setdefault(text, len(texts)+1)

    for key in sorted(required):
        package = packages[key]
        indexes = ", ".join(str(include(path)) for path in collect(package))
        manifest.append(f"{key[0]} {key[1]} | {package['license']} | texts {indexes}")
    data = include(desktop / "licenses/minecraft-data-MIT.txt")
    manifest.append(f"PrismarineJS minecraft-data 3.120.0 | MIT | text {data}")
    noto = include(desktop / "licenses/NotoSansThai-OFL.txt")
    manifest.append(f"Noto Sans Thai | OFL-1.1 | text {noto}")
    manifest.extend(f"\n--- Text {n} ---\n\n{text}" for text, n in texts.items())
    output = desktop / "target/third-party/THIRD-PARTY-NOTICES.txt"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(manifest)+"\n", encoding="utf8")
    print(f"{len(required)} runtime dependencies plus minecraft-data and Noto Sans Thai, {len(texts)} texts")


if __name__ == "__main__":
    main()
