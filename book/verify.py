"""Check chapter links and complete Puppet examples after mdBook expands includes."""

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


def verify():
    book = Path("target/book").resolve()
    chapters = {
        path: Chapter(path)
        for path in book.rglob("*.html")
        if path.name not in {"404.html", "toc.html", "print.html", "index.html"}
    }
    if not any(page.examples for page in chapters.values()):
        raise SystemExit("No Puppet examples found. Build the book first.")

    with TemporaryDirectory() as directory:
        for path, page in chapters.items():
            for link in page.links:
                url = urlsplit(link)
                if url.scheme or url.netloc:
                    continue
                target = (path.parent / unquote(url.path)).resolve() if url.path else path
                missing_anchor = (
                    url.fragment
                    and target in chapters
                    and unquote(url.fragment) not in chapters[target].ids
                )
                if not target.is_file() or missing_anchor:
                    raise SystemExit(f"{path.name} has a broken link to {link}")

            for number, source in enumerate(page.examples, 1):
                example = Path(directory) / f"{path.stem}-{number}.puppet"
                example.write_text(source, encoding="utf-8")
                subprocess.run(
                    ["target/debug/puppet", "check", example],
                    stdout=subprocess.DEVNULL,
                    check=True,
                )

    count = sum(len(page.examples) for page in chapters.values())
    print(f"Checked links in {len(chapters)} chapters and validated {count} examples.")


if __name__ == "__main__":
    verify()
