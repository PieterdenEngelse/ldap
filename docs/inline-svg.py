"""Replace each embedded SVG <img> in a pandoc HTML page with the SVG file
itself, so links inside the drawing can be clicked (an <img> cannot hold
live links). Usage: python3 inline-svg.py page.html file.svg [file.svg ...]
Each <img> whose base64 data decodes to one of the given files is swapped
for that file's markup; anything else is left alone."""
import base64
import re
import sys

page, svgs = sys.argv[1], sys.argv[2:]
html = open(page, encoding="utf-8").read()
markup = {open(f, encoding="utf-8").read().strip() for f in svgs}

def swap(m: re.Match) -> str:
    svg = base64.b64decode(m.group(1)).decode("utf-8").strip()
    return svg if svg in markup else m.group(0)

html, n = re.subn(r'<img[^>]*src="data:image/svg\+xml;base64,([A-Za-z0-9+/=]+)"[^>]*>', swap, html)
open(page, "w", encoding="utf-8").write(html)
print(f"{page}: {n} svg image(s) checked")
