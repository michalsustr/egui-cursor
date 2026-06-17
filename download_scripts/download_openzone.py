#!/usr/bin/env python3
"""Download and convert OpenZone cursors into library-ready .xcursor files."""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
import tempfile
import textwrap
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Dict, List, Tuple

OPENZONE_REPO = "https://github.com/ducakar/openzone-cursors.git"

OPENZONE_VARIANT_MAP: Dict[str, str] = {
    "OpenZone_Black": "OpenZoneBlack",
    "OpenZone_Black_Slim": "OpenZoneBlackSlim",
    "OpenZone_White": "OpenZoneWhite",
    "OpenZone_White_Slim": "OpenZoneWhiteSlim",
    "OpenZone_Ice": "OpenZoneIce",
    "OpenZone_Ice_Slim": "OpenZoneIceSlim",
    "OpenZone_Fire": "OpenZoneFire",
    "OpenZone_Fire_Slim": "OpenZoneFireSlim",
}

EGUI_ICON_TO_OPENZONE_ALIAS: Dict[str, str] = {
    "Default": "default",
    "ContextMenu": "context-menu",
    "Help": "help",
    "PointingHand": "pointer",
    "Progress": "progress",
    "Wait": "wait",
    "Cell": "cell",
    "Crosshair": "crosshair",
    "Text": "text",
    "VerticalText": "vertical-text",
    "Alias": "alias",
    "Copy": "copy",
    "Move": "move",
    "NoDrop": "no-drop",
    "NotAllowed": "not-allowed",
    "Grab": "grab",
    "Grabbing": "grabbing",
    "AllScroll": "all-scroll",
    "ResizeHorizontal": "ew-resize",
    "ResizeNeSw": "nesw-resize",
    "ResizeNwSe": "nwse-resize",
    "ResizeVertical": "ns-resize",
    "ResizeEast": "e-resize",
    "ResizeSouthEast": "se-resize",
    "ResizeSouth": "s-resize",
    "ResizeSouthWest": "sw-resize",
    "ResizeWest": "w-resize",
    "ResizeNorthWest": "nw-resize",
    "ResizeNorth": "n-resize",
    "ResizeNorthEast": "ne-resize",
    "ResizeColumn": "col-resize",
    "ResizeRow": "row-resize",
    "ZoomIn": "zoom-in",
    "ZoomOut": "zoom-out",
}


def run(cmd: List[str], cwd: Path | None = None, capture: bool = False) -> str:
    proc = subprocess.run(
        cmd,
        cwd=str(cwd) if cwd else None,
        check=True,
        text=True,
        stdout=subprocess.PIPE if capture else None,
        stderr=subprocess.PIPE if capture else None,
    )
    return proc.stdout if capture else ""


def need_cmd(name: str) -> None:
    if shutil.which(name) is None:
        raise SystemExit(f"error: required command not found: {name}")


def clone_repo(repo: str, ref: str, dst: Path) -> None:
    try:
        run(["git", "clone", "--quiet", "--depth", "1", "--branch", ref, repo, str(dst)])
    except subprocess.CalledProcessError:
        print(f"warning: shallow clone for ref '{ref}' failed; retrying full fetch for {repo}", file=sys.stderr)
        run(["git", "clone", "--quiet", repo, str(dst)])
        run(["git", "-C", str(dst), "checkout", "--quiet", ref])


def write_source_file(dst: Path, theme: str, repo: str, ref: str, license_name: str) -> None:
    dst.mkdir(parents=True, exist_ok=True)
    fetched = run(["date", "-u", "+%Y-%m-%dT%H:%M:%SZ"], capture=True).strip()
    body = textwrap.dedent(
        f"""\
        theme: {theme}
        source: {repo}
        ref: {ref}
        license: {license_name}
        fetched_at_utc: {fetched}
        """
    )
    (dst / "SOURCE.txt").write_text(body, encoding="utf-8")


def parse_openzone_layout(xml_path: Path) -> Tuple[int, Dict[str, str], Dict[str, Tuple[int, int, List[int]]]]:
    tree = ET.parse(xml_path)
    root = tree.getroot()
    source = root.find("source")
    if source is None:
        raise SystemExit(f"error: missing <source> in {xml_path}")
    size = int(source.attrib["gridsize"])
    margin = int(source.attrib["margin"])
    spacing = int(source.attrib["spacing"])

    aliases = {alias.attrib["name"]: alias.attrib["target"] for alias in root.findall("alias")}

    layout = root.find("layout")
    if layout is None:
        raise SystemExit(f"error: missing <layout> in {xml_path}")

    entries: List[Tuple[str, List[int]]] = []
    for row in layout.findall("row"):
        for cursor in row.findall("cursor"):
            delays = [int(frame.attrib.get("delay", "50")) for frame in cursor.findall("frame")]
            entries.append((cursor.attrib["name"], delays))

    defs: Dict[str, Tuple[int, int, List[int]]] = {}
    for idx, (name, delays) in enumerate(entries):
        col = idx % 8
        row = idx // 8
        x0 = margin + col * (size + spacing)
        y0 = margin + row * (size + spacing)
        defs[name] = (x0, y0, delays)

    return size, aliases, defs


def resolve_alias(name: str, aliases: Dict[str, str]) -> str:
    target = name
    seen = set()
    while target in aliases and target not in seen:
        seen.add(target)
        target = aliases[target]
    return target


def hotspot_from_sheet(hotspots_png: Path, size: int, x0: int, y0: int) -> Tuple[int, int]:
    txt = run(
        ["convert", str(hotspots_png), "-crop", f"{size}x{size}+{x0}+{y0}", "txt:-"],
        capture=True,
    )
    first_nontransparent: Tuple[int, int] | None = None
    pixel_re = re.compile(r"^\s*(\d+),(\d+):\s+\((\d+),(\d+),(\d+),(\d+)\)")

    for line in txt.splitlines():
        m = pixel_re.match(line)
        if not m:
            continue
        x, y, r, g, b, a = map(int, m.groups())
        if a == 0:
            continue
        if first_nontransparent is None:
            first_nontransparent = (x, y)
        if r > 120 and g < 80 and b < 80:
            return x, y

    return first_nontransparent if first_nontransparent is not None else (0, 0)


def crop_frame(input_png: Path, size: int, x0: int, y0: int, output_png: Path) -> None:
    run(
        [
            "convert",
            str(input_png),
            "-crop",
            f"{size}x{size}+{x0}+{y0}",
            "+repage",
            str(output_png),
        ]
    )


def stage_openzone(tmp_root: Path, out_dir: Path, openzone_ref: str) -> None:
    tmp = tmp_root / "openzone"
    print(f"==> Fetching OpenZone Cursors ({openzone_ref})")
    clone_repo(OPENZONE_REPO, openzone_ref, tmp)

    src_root = tmp / "src"
    for src_name, out_theme in OPENZONE_VARIANT_MAP.items():
        src_dir = src_root / src_name
        if not src_dir.is_dir():
            raise SystemExit(f"error: missing OpenZone variant directory: {src_dir}")

        xml_path = src_dir / f"{src_name}.xml"
        size, aliases, defs = parse_openzone_layout(xml_path)
        hotspots_png = src_dir / "hotspots.png"

        out_theme_dir = out_dir / out_theme
        shutil.rmtree(out_theme_dir, ignore_errors=True)
        out_theme_dir.mkdir(parents=True, exist_ok=True)
        write_source_file(out_theme_dir, out_theme, OPENZONE_REPO, openzone_ref, "MIT")
        if (tmp / "COPYING").exists():
            shutil.copy2(tmp / "COPYING", out_theme_dir / "LICENSE-MIT.txt")

        print(f"    {out_theme}")

        for icon_name, alias_name in EGUI_ICON_TO_OPENZONE_ALIAS.items():
            target = resolve_alias(alias_name, aliases)
            if target not in defs:
                raise SystemExit(f"error: {src_name}: unresolved cursor for {icon_name} -> {alias_name} -> {target}")

            x0, y0, delays = defs[target]
            hx, hy = hotspot_from_sheet(hotspots_png, size, x0, y0)

            with tempfile.TemporaryDirectory() as td:
                tdir = Path(td)
                conf = tdir / "cursor.conf"
                lines: List[str] = []

                frame_count = len(delays) if delays else 1
                for frame_idx in range(frame_count):
                    delay = delays[frame_idx] if delays else None
                    src_frame = src_dir / f"{frame_idx}.png"
                    if not src_frame.exists():
                        src_frame = src_dir / "0.png"
                    out_frame = tdir / f"frame_{frame_idx}.png"
                    crop_frame(src_frame, size, x0, y0, out_frame)
                    if delay is None:
                        lines.append(f"{size} {hx} {hy} {out_frame}")
                    else:
                        lines.append(f"{size} {hx} {hy} {out_frame} {delay}")

                conf.write_text("\n".join(lines) + "\n", encoding="utf-8")
                out_file = out_theme_dir / f"{icon_name}.xcursor"
                run(["xcursorgen", str(conf), str(out_file)])


def parse_args(argv: List[str]) -> Path:
    if len(argv) > 2:
        raise SystemExit("usage: download_openzone.py [output_dir]")
    return Path(argv[1]) if len(argv) == 2 else Path("assets/cursors")


def main(argv: List[str]) -> int:
    out_dir = parse_args(argv)
    openzone_ref = os.environ.get("OPENZONE_REF", "master")

    for cmd in ["git", "date", "xcursorgen", "convert"]:
        need_cmd(cmd)

    out_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as tmp:
        stage_openzone(Path(tmp), out_dir, openzone_ref)

    print("==> OpenZone done")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
