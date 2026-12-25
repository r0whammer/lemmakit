"""Check local navigation in the generated crate manual and public API."""
from functools import cache
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.links = []
        self.images = set()
        self.ids = set()
        self.feed(path.read_text(encoding="utf-8"))

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            self.ids.add(attrs["id"])
        if tag == "a" and "href" in attrs:
            self.links.append(attrs["href"])
        if tag == "img":
            self.images.add(attrs["src"])


page = cache(Page)
root = Path("target/doc/lemmakit").resolve()
home = root / "index.html"
assert "https://github.com/r0whammer/lemmakit" in page(home).links
assets = "https://r0whammer.github.io/lemmakit/assets/"
for pose in ("inspector", "curiosity", "mathematician", "proof-writer"):
    name = pose + ".png"
    assert assets + name in page(home).images, name
    source = Path("docs/assets") / name
    data = source.read_bytes()
    assert data.startswith(b"\x89PNG\r\n\x1a\n"), name
    assert data[25] == 6, f"{name} needs an RGBA PNG header"
    if (root.parent / "assets").exists():
        assert (root.parent / "assets" / name).read_bytes() == data, name
assert {"quickstart", "configuration", "audit-semantics", "regression-review"} <= page(home).ids
for path in root.glob("*.html"):
    for link in page(path).links:
        url = urlsplit(link)
        if url.scheme or url.netloc:
            continue
        dest = (path.parent / unquote(url.path)).resolve() if url.path else path
        assert dest.is_file(), (path, link)
        if url.fragment:
            if dest.name.endswith(".rs.html") and all(x.isdigit() for x in url.fragment.split("-")):
                assert set(url.fragment.split("-")) <= page(dest).ids, (path, link)
                continue
            assert {url.fragment, unquote(url.fragment)} & page(dest).ids, (path, link)
print("Checked local links and anchors across", len(list(root.glob("*.html"))), "pages")
