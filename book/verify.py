"""Check chapter links and complete Puppet examples after mdBook expands includes."""

import shutil
import subprocess
from html.parser import HTMLParser
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import unquote, urlsplit


class Chapter(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.ids = set()
        self.links = []
        self.examples = []
        self.in_main = False
        self.in_example = False
        html = path.read_text(encoding="utf-8")
        if "{{#include" in html:
            raise SystemExit(f"Unresolved include in {path.name}")
        self.feed(html)
        self.close()

    def handle_starttag(self, tag, attrs):
        if tag == "main":
            self.in_main = True
        if not self.in_main:
            return

        attrs = dict(attrs)
        if "id" in attrs:
            self.ids.add(attrs["id"])
        if tag == "a" and "href" in attrs:
            self.links.append(attrs["href"])
        if tag == "img":
            self.links.append(attrs["src"])
        if tag == "code" and "language-puppet" in attrs.get("class", "").split():
            self.in_example = True
            self.examples.append("")

    def handle_data(self, data):
        if self.in_example:
            self.examples[-1] += data

    def handle_endtag(self, tag):
        if tag == "code":
            self.in_example = False
        if tag == "main":
            self.in_main = False


def verify_links(book):
    """Check links inside the published directory and return each chapter once."""
    book = book.resolve()
    pages = {
        path: Chapter(path)
        for path in book.rglob("*.html")
        if path.name not in {"404.html", "toc.html", "print.html"}
    }
    for path, page in pages.items():
        for link in page.links:
            url = urlsplit(link)
            if url.scheme or url.netloc:
                continue
            target = (path.parent / unquote(url.path)).resolve() if url.path else path
            if book not in target.parents or not target.is_file():
                raise SystemExit(f"{path.name} has a broken link to {link}")
            if not url.fragment or target not in pages:
                continue
            if unquote(url.fragment) not in pages[target].ids:
                raise SystemExit(f"{path.name} has a broken link to {link}")

    # mdBook copies the first chapter to index.html. Run its examples once.
    pages.pop(book / "index.html", None)
    return pages


def verify():
    chapters = verify_links(Path("target/book"))
    count = sum(len(page.examples) for page in chapters.values())
    if not count:
        raise SystemExit("No Puppet examples found. Build the book first.")

    with TemporaryDirectory() as directory:
        shutil.copytree("examples/textures", Path(directory) / "textures")
        for path, page in chapters.items():
            for number, source in enumerate(page.examples, 1):
                example = Path(directory) / f"{path.stem}-{number}.puppet"
                example.write_text(source, encoding="utf-8")
                subprocess.run(
                    ["target/debug/puppet", "check", example],
                    stdout=subprocess.DEVNULL,
                    check=True,
                )

    print(f"Checked links in {len(chapters)} chapters and validated {count} examples.")


if __name__ == "__main__":
    verify()
