#!/usr/bin/env python3
"""The alternate app icons (Settings › Appearance › App Icon).

Each is an Icon Composer document, assets/app-icons/<key>.icon, made from the default
icon's own layers (assets/AppIcon.icon) in the theme's colours, and rendered by Icon
Composer to assets/app-icons/<key>.png, the picture the app puts in the Dock. The themes
are designed in Figma (🎨 Brand · App icon › Alternate app icons).

    scripts/app-icons.py          # write the documents and render them (needs Xcode's
                                  # Icon Composer and ImageMagick)
"""

import json
import random
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = ROOT / "assets/AppIcon.icon"
OUT = ROOT / "assets/app-icons"
ICTOOL = Path(
    "/Applications/Xcode.app/Contents/Applications/Icon Composer.app"
    "/Contents/Executables/ictool"
)
SIZE = 512
# The icon itself, centred in SIZE: the margin every Dock icon has (824 of 1024).
BODY = 412
# Settings shows each at 64 pt: thumbs/<key>.png, made at that size on a 2x screen (the app
# draws a picture shrunk a lot with jagged edges), the default's in both appearances too.
THUMB, THUMB_BODY = 128, 103

# Background (top, bottom); glow orbs (colour, strength) violet, rose, amber places;
# corona (inner, outer); disc; rim stops; flap; extras. None hides a layer.
THEMES = {
    "daybreak": dict(bg=("#FFF7EE", "#F9D6C3"), orbs=[("#FF9A62", .7), ("#FF6F91", .55), ("#FFD36B", .7)],
                     corona=("#FFB38A", "#FF7FA8"), disc="#2A1E2E",
                     rim=[("#FFC85C", 0), ("#FF7A59", .55), ("#E0457B", 1)], flap="#2A1E2E"),
    "borealis": dict(bg=("#06202A", "#020709"), orbs=[("#1FD1B0", .9), ("#6BEA8E", .6), ("#3D7BFF", .55)],
                     corona=("#5CF2C2", "#2E9BFF"), disc="#03090B",
                     rim=[("#3D7BFF", 0), ("#1FD1B0", .55), ("#B6FF7A", 1)], flap="#EFFFF9", stars=(26, 7, "#FFFFFF")),
    "ember": dict(bg=("#22090A", "#080203"), orbs=[("#FF3B2F", .95), ("#FF7A1A", .7), ("#FFC93C", .6)],
                  corona=("#FF8A3D", "#FF2E4D"), disc="#0A0304",
                  rim=[("#FF2E4D", 0), ("#FF7A1A", .55), ("#FFE066", 1)], flap="#FFF4EA"),
    "tide": dict(bg=("#0A2246", "#020A16"), orbs=[("#1E6BFF", .95), ("#18C1E0", .6), ("#7DF0FF", .45)],
                 corona=("#7DE3FF", "#3D6BFF"), disc="#020814",
                 rim=[("#3D6BFF", 0), ("#18C1E0", .55), ("#C8FBFF", 1)], flap="#F0FBFF"),
    "graphite": dict(bg=("#3A3A3F", "#121214"), orbs=[("#FFFFFF", .28), ("#BFBFC6", .22), ("#FFFFFF", .14)],
                     corona=("#FFFFFF", "#9A9AA3"), disc="#0B0B0D",
                     rim=[("#8E8E96", 0), ("#FFFFFF", .55), ("#B9B9C0", 1)], flap="#F2F2F4"),
    "paper": dict(bg=("#F7F4EE", "#ECE6DA"), orbs=None, corona=None, disc="#1C1729",
                  rim=[("#E5484D", 0), ("#E5484D", 1)], flap="#1C1729"),
    "full-moon": dict(bg=("#141A3D", "#05071A"), orbs=[("#3E4FD8", .7), ("#7A5CFF", .45), ("#2B7BD8", .35)],
                      corona=("#E8ECFF", "#7F8CFF"), disc="moon",
                      rim=[("#FFFFFF", 0), ("#E4E1FF", .55), ("#B9C2FF", 1)], flap="#F5F3EF", stars=(34, 3, "#FFFFFF")),
    "synthwave": dict(bg=("#1D0636", "#07010F"), orbs=[("#B026FF", .9), ("#FF2E9A", .7), ("#22E4FF", .45)],
                      corona=("#FF4FB0", "#7A2BFF"), disc="sun",
                      rim=[("#22E4FF", 0), ("#B026FF", .55), ("#FF2E9A", 1)], flap="#E9FDFF", stars=(14, 11, "#FFB8E6")),
    "sakura": dict(bg=("#FFF3F7", "#F8CFDF"), orbs=[("#FF7EB3", .55), ("#FFB3CF", .6), ("#C990FF", .4)],
                   corona=("#FF9CC4", "#D9A6FF"), disc="#3A1631",
                   rim=[("#C990FF", 0), ("#FF6FA5", .55), ("#FFB38A", 1)], flap="#3A1631"),
    "spectrum": dict(bg=("#17141F", "#060509"), orbs=[("#6B4DFF", .8), ("#20C997", .5), ("#FF5FA2", .45)],
                     corona=("#FFFFFF", "#8B7CFF"), disc="#08070C",
                     rim=[("#7B61FF", 0), ("#2F80ED", .2), ("#20C997", .4), ("#F2C94C", .6), ("#FF8A3D", .8), ("#EB5757", 1)],
                     flap="#F5F3EF"),
    "luxe": dict(bg=("#121110", "#030303"), orbs=[("#C9973B", .35), ("#8A6420", .3), ("#F7E3A1", .2)],
                 corona=("#F7E3A1", "#8A6420"), disc="#050505",
                 rim=[("#8A6420", 0), ("#F7E3A1", .5), ("#C9973B", 1)], flap="gold"),
}

HEAD = '<svg width="1024" height="1024" viewBox="0 0 1024 1024" fill="none" xmlns="http://www.w3.org/2000/svg">\n'
DISC_PATH = re.search(r' d="([^"]+)"', (BASE / "Assets/eclipse-disc.svg").read_text()).group(1)
SUN_PATH = (
    "M512 760L404.908 714H619.092L512 760ZM674.966 690H349.034L297.816 668H726.184L674.966 690Z"
    "M777.402 626C774.631 633.445 771.54 640.785 768.137 648H255.862C252.459 640.785 249.369 633.445 246.598 626H777.402Z"
    "M789.023 586C787.308 594.082 785.239 602.09 782.82 610H241.18C238.761 602.09 236.691 594.082 234.976 586H789.023Z"
    "M794.433 548C793.79 556.718 792.747 565.394 791.305 574H232.695C231.253 565.394 230.21 556.718 229.567 548H794.433Z"
    "M512 243.991C559.957 243.991 607.128 256.169 649.092 279.384C691.055 302.599 726.436 336.091 751.917 376.718"
    "C777.398 417.346 792.145 463.779 794.774 511.663C795.294 521.125 795.335 530.582 794.908 540H229.092"
    "C228.665 530.582 228.706 521.125 229.226 511.663C231.855 463.779 246.602 417.346 272.083 376.718"
    "C297.564 336.091 332.945 302.599 374.908 279.384C416.872 256.169 464.043 243.991 512 243.991Z"
)


def srgb(hex_colour):
    r, g, b = (int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5))
    return f"srgb:{r:.5f},{g:.5f},{b:.5f},1.00000"


def glow(orbs):
    svg = (BASE / "Assets/glow.svg").read_text()
    for i, (colour, peak) in enumerate(orbs):
        block = re.search(rf'(<radialGradient id="paint{i}_radial[^>]*>)(.*?)(</radialGradient>)', svg, re.S)
        stops = (f'\n<stop stop-color="{colour}" stop-opacity="{peak}"/>'
                 f'\n<stop offset="0.5" stop-color="{colour}" stop-opacity="{peak * .55:.4f}"/>'
                 f'\n<stop offset="1" stop-color="{colour}" stop-opacity="0"/>\n')
        svg = svg[:block.start(2)] + stops + svg[block.end(2):]
    return svg


def corona(inner, outer):
    svg = (BASE / "Assets/corona.svg").read_text()
    stops = (f'\n<stop offset="0.5" stop-color="{inner}" stop-opacity="0.75"/>'
             f'\n<stop offset="0.72" stop-color="{outer}" stop-opacity="0.4"/>'
             f'\n<stop offset="1" stop-color="{outer}" stop-opacity="0"/>\n')
    return re.sub(r'(<radialGradient[^>]*>).*?(</radialGradient>)', lambda m: m.group(1) + stops + m.group(2), svg, flags=re.S)


def rim(stops):
    svg = (BASE / "Assets/eclipse-rim.svg").read_text()
    body = "".join(f'\n<stop offset="{at}" stop-color="{colour}"/>' for colour, at in stops) + "\n"
    return re.sub(r'(<linearGradient[^>]*>).*?(</linearGradient>)', lambda m: m.group(1) + body + m.group(2), svg, flags=re.S)


def disc(kind):
    if kind == "moon":
        craters = "".join(
            f'<circle cx="{x}" cy="{y}" r="{r}" fill="#B4ADD6" fill-opacity="0.55"/>\n'
            for x, y, r in [(420, 380, 64), (590, 450, 44), (520, 300, 30), (660, 345, 24), (455, 505, 26)]
        )
        return (HEAD + f'<path d="{DISC_PATH}" fill="url(#moon)"/>\n' + craters +
                '<defs>\n<radialGradient id="moon" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" '
                'gradientTransform="translate(444 430) scale(330)">\n'
                '<stop stop-color="#FBFAFF"/>\n<stop offset="0.6" stop-color="#DCD7F2"/>\n'
                '<stop offset="1" stop-color="#A9A2CF"/>\n</radialGradient>\n</defs>\n</svg>\n')
    if kind == "sun":
        return (HEAD + f'<path d="{SUN_PATH}" fill="url(#sun)"/>\n'
                '<defs>\n<linearGradient id="sun" x1="512" y1="243.991" x2="512" y2="760" gradientUnits="userSpaceOnUse">\n'
                '<stop stop-color="#FFE45C"/>\n<stop offset="0.45" stop-color="#FF8A3D"/>\n'
                '<stop offset="1" stop-color="#FF2E9A"/>\n</linearGradient>\n</defs>\n</svg>\n')
    return HEAD + f'<path d="{DISC_PATH}" fill="{kind}"/>\n</svg>\n'


def flap(fill):
    svg = (BASE / "Assets/flap.svg").read_text()
    if fill != "gold":
        return svg.replace('fill="#F5F3EF"', f'fill="{fill}"')
    svg = svg.replace('fill="#F5F3EF"', 'fill="url(#gold)"')
    return svg.replace("</svg>", '<defs>\n<linearGradient id="gold" x1="124" y1="0" x2="900" y2="0" '
                       'gradientUnits="userSpaceOnUse">\n<stop stop-color="#C9973B"/>\n'
                       '<stop offset="0.5" stop-color="#F7E3A1"/>\n<stop offset="1" stop-color="#B07F2C"/>\n'
                       '</linearGradient>\n</defs>\n</svg>')


def stars(count, seed, colour):
    rng = random.Random(seed)
    dots = "".join(
        f'<circle cx="{60 + rng.random() * 900:.1f}" cy="{50 + rng.random() * 520:.1f}" '
        f'r="{3.5 if rng.random() < .2 else 2}" fill="{colour}" fill-opacity="{.35 + rng.random() * .6:.2f}"/>\n'
        for _ in range(count)
    )
    return HEAD + dots + "</svg>\n"


def document(theme):
    """icon.json: the default's groups and glass, one look in every appearance (an
    alternate is the colours it shows), the layers the theme has."""
    gradient = {"linear-gradient": [srgb(theme["bg"][0]), srgb(theme["bg"][1])],
                "orientation": {"start": {"x": 0.5, "y": 0}, "stop": {"x": 0.5, "y": 1}}}
    light = []
    if theme.get("stars"):
        light.append({"name": "stars", "image-name": "stars.svg", "glass": False})
    if theme["corona"]:
        light.append({"name": "corona", "image-name": "corona.svg", "glass": False})
    if theme["orbs"]:
        light.append({"name": "glow", "image-name": "glow.svg", "glass": False})
    groups = [
        {"name": "Flap", "layers": [{"name": "flap", "image-name": "flap.svg", "glass": True}],
         "shadow": {"kind": "layer-color", "opacity": 0.5},
         "translucency": {"enabled": True, "value": 0.15},
         "specular-specializations": [{"value": True}]},
        {"name": "Eclipse", "layers": [
            {"name": "eclipse-rim", "image-name": "eclipse-rim.svg", "glass": True},
            {"name": "eclipse-disc", "image-name": "eclipse-disc.svg", "glass": False}],
         "shadow": {"kind": "none", "opacity": 0.5},
         "translucency": {"enabled": False, "value": 0.5},
         "specular-specializations": [{"value": True}]},
    ]
    if light:
        groups.append({"name": "Light", "layers": light, "shadow": {"kind": "none", "opacity": 0.5},
                       "translucency": {"enabled": False, "value": 0.5}})
    return {"fill-specializations": [{"value": gradient}], "groups": groups,
            "supported-platforms": {"squares": "shared"}}


def render(doc, out, size, body, rendition="Default"):
    """Icon Composer's picture of `doc`, `body` px, centred in a `size` px transparent one."""
    subprocess.run([str(ICTOOL), str(doc), "--export-image", "--output-file", str(out),
                    "--platform", "macOS", "--rendition", rendition,
                    "--width", str(body), "--height", str(body), "--scale", "1"],
                   check=True, stdout=subprocess.DEVNULL)
    # Icon Composer draws the icon edge to edge; the Dock's margin goes around it.
    subprocess.run(["magick", str(out), "-background", "none", "-gravity", "center",
                    "-extent", f"{size}x{size}", f"PNG32:{out}"], check=True)


def main():
    if not ICTOOL.exists():
        sys.exit(f"Icon Composer's ictool not found at {ICTOOL}")
    (OUT / "thumbs").mkdir(exist_ok=True)
    render(BASE, OUT / "thumbs/nimbra.png", THUMB, THUMB_BODY)
    render(BASE, OUT / "thumbs/nimbra-dark.png", THUMB, THUMB_BODY, "Dark")
    for key, theme in THEMES.items():
        doc = OUT / f"{key}.icon"
        shutil.rmtree(doc, ignore_errors=True)
        (doc / "Assets").mkdir(parents=True)
        layers = {"flap.svg": flap(theme["flap"]), "eclipse-rim.svg": rim(theme["rim"]),
                  "eclipse-disc.svg": disc(theme["disc"])}
        if theme["orbs"]:
            layers["glow.svg"] = glow(theme["orbs"])
        if theme["corona"]:
            layers["corona.svg"] = corona(*theme["corona"])
        if theme.get("stars"):
            layers["stars.svg"] = stars(*theme["stars"])
        for name, svg in layers.items():
            (doc / "Assets" / name).write_text(svg)
        (doc / "icon.json").write_text(json.dumps(document(theme), indent=2) + "\n")
        render(doc, OUT / f"{key}.png", SIZE, BODY)
        render(doc, OUT / "thumbs" / f"{key}.png", THUMB, THUMB_BODY)
        print(f"{key}: {OUT / f'{key}.png'}")


if __name__ == "__main__":
    main()
