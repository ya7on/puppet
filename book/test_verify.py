"""Regression tests for links in a published mdBook directory."""

import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from verify import verify_links


class BookLinks(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.book = Path(directory.name).resolve() / "book"
        self.book.mkdir()
        (self.book / "index.html").write_text('<main><h1 id="start">Start</h1></main>')

    def check(self, content):
        (self.book / "chapter.html").write_text(f"<main>{content}</main>")
        verify_links(self.book)

    def test_index_link_and_local_image_resolve_inside_the_book(self):
        (self.book / "map.svg").touch()
        self.check('<a href="index.html#start">Start</a><img src="map.svg">')

    def test_missing_fragment_on_index_fails(self):
        with self.assertRaisesRegex(SystemExit, "chapter.html.*index.html#missing"):
            self.check('<a href="index.html#missing">Missing</a>')

    def test_image_outside_the_published_directory_fails_even_if_it_exists(self):
        (self.book.parent / "map.svg").touch()
        with self.assertRaisesRegex(SystemExit, "chapter.html.*map.svg"):
            self.check('<img src="../map.svg">')
