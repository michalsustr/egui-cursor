#!/usr/bin/env python3
"""Download and convert AOSP vectors into library-ready .xcursor files."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
import textwrap
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Dict, List, Tuple

AOSP_REPO = "https://github.com/Tech-Tac/aosp-cursors.git"

AOSP_EGUI_ICON_TO_POINTER_ICON_XML: Dict[str, str] = {
    "Default": "pointer_arrow_vector_icon.xml",
    "ContextMenu": "pointer_context_menu_vector_icon.xml",
    "Help": "pointer_help_vector_icon.xml",
    "PointingHand": "pointer_hand_vector_icon.xml",
    "Progress": "pointer_wait_vector_icon.xml",
    "Wait": "pointer_wait_vector_icon.xml",
    "Cell": "pointer_cell_vector_icon.xml",
    "Crosshair": "pointer_crosshair_vector_icon.xml",
    "Text": "pointer_text_vector_icon.xml",
    "VerticalText": "pointer_vertical_text_vector_icon.xml",
    "Alias": "pointer_alias_vector_icon.xml",
    "Copy": "pointer_copy_vector_icon.xml",
    "Move": "pointer_all_scroll_vector_icon.xml",
    "NoDrop": "pointer_nodrop_vector_icon.xml",
    "NotAllowed": "pointer_nodrop_vector_icon.xml",
    "Grab": "pointer_grab_vector_icon.xml",
    "Grabbing": "pointer_grabbing_vector_icon.xml",
    "AllScroll": "pointer_all_scroll_vector_icon.xml",
    "ResizeHorizontal": "pointer_horizontal_double_arrow_vector_icon.xml",
    "ResizeNeSw": "pointer_top_right_diagonal_double_arrow_vector_icon.xml",
    "ResizeNwSe": "pointer_top_left_diagonal_double_arrow_vector_icon.xml",
    "ResizeVertical": "pointer_vertical_double_arrow_vector_icon.xml",
    "ResizeEast": "pointer_horizontal_double_arrow_vector_icon.xml",
    "ResizeSouthEast": "pointer_top_left_diagonal_double_arrow_vector_icon.xml",
    "ResizeSouth": "pointer_vertical_double_arrow_vector_icon.xml",
    "ResizeSouthWest": "pointer_top_right_diagonal_double_arrow_vector_icon.xml",
    "ResizeWest": "pointer_horizontal_double_arrow_vector_icon.xml",
    "ResizeNorthWest": "pointer_top_left_diagonal_double_arrow_vector_icon.xml",
    "ResizeNorth": "pointer_vertical_double_arrow_vector_icon.xml",
    "ResizeNorthEast": "pointer_top_right_diagonal_double_arrow_vector_icon.xml",
    "ResizeColumn": "pointer_horizontal_double_arrow_vector_icon.xml",
    "ResizeRow": "pointer_vertical_double_arrow_vector_icon.xml",
    "ZoomIn": "pointer_zoom_in_vector_icon.xml",
    "ZoomOut": "pointer_zoom_out_vector_icon.xml",
}

AOSP_FILL_COLORS: Dict[str, str] = {
    "?attr/pointerIconVectorFill": "#F7F7F7",
    "?attr/pointerIconVectorStroke": "#171717",
    "?attr/pointerIconVectorFillInverse": "#171717",
    "?attr/pointerIconVectorStrokeInverse": "#F7F7F7",
}

AOSP_RASTER_SUPERSAMPLE: float = 16.0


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


def parse_dp(value: str) -> float:
    stripped = value.strip()
    if not stripped.endswith("dp"):
        raise ValueError(f"expected dp unit, got: {value!r}")
    return float(stripped[:-2])


def parse_aosp_pointer_icon(icon_xml_path: Path) -> Tuple[str, float, float]:
    tree = ET.parse(icon_xml_path)
    root = tree.getroot()
    android_ns = "{http://schemas.android.com/apk/res/android}"
    drawable = root.attrib.get(f"{android_ns}bitmap")
    hot_x = root.attrib.get(f"{android_ns}hotSpotX")
    hot_y = root.attrib.get(f"{android_ns}hotSpotY")
    if not drawable or not hot_x or not hot_y:
        raise SystemExit(f"error: malformed pointer icon xml: {icon_xml_path}")
    if not drawable.startswith("@drawable/"):
        raise SystemExit(f"error: unsupported drawable reference in {icon_xml_path}: {drawable}")
    return drawable.removeprefix("@drawable/"), parse_dp(hot_x), parse_dp(hot_y)


def resolve_aosp_drawable_xml(vector_root: Path, drawable_name: str) -> Path:
    drawable_path = vector_root / "drawable" / f"{drawable_name}.xml"
    if not drawable_path.exists():
        nested = vector_root / "drawable" / "pointer_wait" / f"{drawable_name}.xml"
        if nested.exists():
            return nested
        raise SystemExit(f"error: missing drawable xml for {drawable_name}")

    tree = ET.parse(drawable_path)
    root = tree.getroot()
    if root.tag == "animation-list":
        android_ns = "{http://schemas.android.com/apk/res/android}"
        first_item = root.find("item")
        if first_item is None:
            raise SystemExit(f"error: empty animation-list in {drawable_path}")
        frame_ref = first_item.attrib.get(f"{android_ns}drawable")
        if not frame_ref or not frame_ref.startswith("@drawable/"):
            raise SystemExit(f"error: unsupported animation drawable reference in {drawable_path}")
        return resolve_aosp_drawable_xml(vector_root, frame_ref.removeprefix("@drawable/"))

    return drawable_path


def aosp_vector_to_svg(vector_xml_path: Path) -> Tuple[str, float, float]:
    tree = ET.parse(vector_xml_path)
    root = tree.getroot()
    if root.tag != "vector":
        raise SystemExit(f"error: expected <vector> root in {vector_xml_path}")
    android_ns = "{http://schemas.android.com/apk/res/android}"

    width_dp = parse_dp(root.attrib[f"{android_ns}width"])
    height_dp = parse_dp(root.attrib[f"{android_ns}height"])
    viewport_w = float(root.attrib[f"{android_ns}viewportWidth"])
    viewport_h = float(root.attrib[f"{android_ns}viewportHeight"])

    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {viewport_w} {viewport_h}" '
        f'width="{width_dp}" height="{height_dp}">'
    ]
    for path_node in root.findall("path"):
        d = path_node.attrib.get(f"{android_ns}pathData")
        if not d:
            continue
        fill_attr = path_node.attrib.get(f"{android_ns}fillColor", "#FFFFFF")
        fill = AOSP_FILL_COLORS.get(fill_attr, fill_attr if fill_attr.startswith("#") else "#FFFFFF")
        parts.append(f'<path d="{d}" fill="{fill}"/>')
    parts.append("</svg>")
    return "".join(parts), width_dp, height_dp


def render_svg_to_png(svg: str, width_px: int, height_px: int, output_png: Path) -> None:
    with tempfile.TemporaryDirectory() as td:
        td_path = Path(td)
        svg_path = td_path / "cursor.svg"
        svg_path.write_text(svg, encoding="utf-8")
        run(
            [
                "convert",
                "-background",
                "none",
                str(svg_path),
                "-alpha",
                "set",
                "-resize",
                f"{width_px}x{height_px}",
                f"PNG32:{output_png}",
            ]
        )


def stage_aosp(tmp_root: Path, out_dir: Path, aosp_ref: str) -> None:
    tmp = tmp_root / "aosp"
    family_dir = out_dir / "Aosp"

    print(f"==> Fetching AOSP Cursors ({aosp_ref})")
    clone_repo(AOSP_REPO, aosp_ref, tmp)

    shutil.rmtree(family_dir, ignore_errors=True)
    family_dir.mkdir(parents=True, exist_ok=True)

    write_source_file(
        family_dir,
        "Aosp",
        AOSP_REPO,
        aosp_ref,
        "Apache-2.0 Android cursor assets only; repository also contains GPLv3 tooling",
    )

    notice = tmp / "NOTICE"
    if notice.exists():
        shutil.copy2(notice, family_dir / "NOTICE-AOSP-APACHE-2.0.txt")

    vector = tmp / "vector"
    if not vector.is_dir():
        raise SystemExit("error: expected AOSP vector directory was not found")

    print("    Aosp")
    for icon_name, pointer_icon_xml in AOSP_EGUI_ICON_TO_POINTER_ICON_XML.items():
        icon_xml_path = vector / pointer_icon_xml
        if not icon_xml_path.exists():
            raise SystemExit(f"error: missing AOSP pointer icon xml: {icon_xml_path}")

        drawable_name, hot_x_dp, hot_y_dp = parse_aosp_pointer_icon(icon_xml_path)
        drawable_xml = resolve_aosp_drawable_xml(vector, drawable_name)
        svg, width_dp, height_dp = aosp_vector_to_svg(drawable_xml)

        width_px = max(1, int(round(width_dp * AOSP_RASTER_SUPERSAMPLE)))
        height_px = max(1, int(round(height_dp * AOSP_RASTER_SUPERSAMPLE)))
        hot_x = min(width_px - 1, max(0, int(round(hot_x_dp * AOSP_RASTER_SUPERSAMPLE))))
        hot_y = min(height_px - 1, max(0, int(round(hot_y_dp * AOSP_RASTER_SUPERSAMPLE))))

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            frame_png = td_path / "frame.png"
            render_svg_to_png(svg, width_px, height_px, frame_png)

            conf = td_path / "cursor.conf"
            conf.write_text(f"{width_px} {hot_x} {hot_y} {frame_png}\n", encoding="utf-8")
            run(["xcursorgen", str(conf), str(family_dir / f"{icon_name}.xcursor")])


def parse_args(argv: List[str]) -> Path:
    if len(argv) > 2:
        raise SystemExit("usage: download_aosp.py [output_dir]")
    return Path(argv[1]) if len(argv) == 2 else Path("assets/cursors")


def main(argv: List[str]) -> int:
    out_dir = parse_args(argv)
    aosp_ref = os.environ.get("AOSP_REF", "master")

    for cmd in ["git", "date", "xcursorgen", "convert"]:
        need_cmd(cmd)

    out_dir.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as tmp:
        stage_aosp(Path(tmp), out_dir, aosp_ref)

    print("==> AOSP done")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
