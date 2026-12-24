"""Verify that packaged README navigation works without an external checkout."""
from html.parser import HTMLParser
import posixpath
import re
from urllib.parse import unquote, urlsplit

READMES = (
    "README.md",
    "docs/readme/README.ja.md",
    "docs/readme/README.zh-CN.md",
    "docs/readme/README.zh-TW.md",
    "docs/readme/README.ko.md",
)
GUIDE = "docs/languages.md"


class _HtmlLinks(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        key = {"a": "href", "img": "src"}.get(tag)
        if key and attrs.get(key):
            self.links.append(attrs[key])


def _links(text):
    # Command examples may mention source paths without linking to bundle files.
    text = re.sub(r"(?ms)^\x60{3}.*?^\x60{3}[^\n]*\n?", "", text)
    inline = re.findall(r"\[[^\]\n]+\]\((<?[^\s)<>]+>?)(?:\s+\"[^\"]*\")?\)", text)
    html = _HtmlLinks()
    html.feed(text)
    return [x.strip("<>") for x in inline] + html.links


def verify_readme_links(documents):
    """Check only explicitly bundled documents; never fetch network links."""
    required = set(READMES)
    if not required | {GUIDE} <= documents.keys():
        raise ValueError("Missing packaged language README or guide")
    for source in READMES + (GUIDE,):
        reachable = set()
        for link in _links(documents[source].decode("utf-8")):
            parsed = urlsplit(link)
            if parsed.scheme or parsed.netloc:
                if parsed.scheme != "https" or parsed.username or parsed.password:
                    raise ValueError(f"Unsafe external documentation link in {source}")
                continue
            if not parsed.path:
                continue  # Same-page heading.
            path = unquote(parsed.path)
            if "\\" in path or path.startswith("/"):
                raise ValueError(f"Nonrelative documentation path in {source}")
            target = posixpath.normpath(posixpath.join(posixpath.dirname(source), path))
            if target == ".." or target.startswith("../") or target not in documents:
                raise ValueError(f"Missing packaged relative link in {source}: {target}")
            reachable.add(target)
        if not required <= reachable:
            raise ValueError(f"Incomplete packaged language navigation in {source}")
