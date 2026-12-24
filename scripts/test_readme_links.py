"""Anonymous regression tests of packaged multilingual documentation links."""
import posixpath
import unittest
from readme_links import GUIDE, READMES, verify_readme_links


def fixture():
    image = "docs/example.png"
    docs = {image: b"synthetic image placeholder"}
    for source in READMES + (GUIDE,):
        folder = posixpath.dirname(source) or "."
        links = [f"[Language]({posixpath.relpath(n, folder)})" for n in READMES]
        links.append(f"![Example]({posixpath.relpath(image, folder)})")
        links.append("[Build source](https://github.com/example/repository)")
        docs[source] = "\n".join(links).encode("utf-8")
    return docs


class ReadmeLinks(unittest.TestCase):
    def test_nested_readmes_and_guide(self):
        verify_readme_links(fixture())

    def test_missing_relative_image(self):
        docs = fixture()
        del docs["docs/example.png"]
        with self.assertRaisesRegex(ValueError, "Missing packaged relative link"):
            verify_readme_links(docs)

    def test_relative_path_escape(self):
        docs = fixture()
        docs[READMES[1]] += b"\n[escape](../../../outside.txt)"
        with self.assertRaisesRegex(ValueError, "Missing packaged relative link"):
            verify_readme_links(docs)

    def test_incomplete_language_navigation(self):
        docs = fixture()
        first = READMES[0]
        docs[first] = docs[first].replace(b"[Language](docs/readme/README.ko.md)", b"")
        with self.assertRaisesRegex(ValueError, "Incomplete packaged language navigation"):
            verify_readme_links(docs)


if __name__ == "__main__":
    unittest.main()
