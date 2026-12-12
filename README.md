# Principles of Digital Communication

Original study notes for Robert G. Gallager’s *Principles of Digital Communication* ([Cambridge University Press, 2008](https://www.cambridge.org/core/books/principles-of-digital-communication/8EC09E974B567D5A045A4438759DE077), ISBN 978-0-521-87907-1). All nine chapters and 227 numbered sections and subsections follow the [printed contents](https://assets.cambridge.org/97805218/79071/toc/9780521879071_toc.pdf).

- [Start here](start.md) for reading paths and paired models.
- [Chapter index](CHAPTERS.md) for reading the Markdown on GitHub.
- Intended Pages URL: [textbook reader](https://reverse-distill-computer-textbooks.github.io/principles_of_digital_communication/). This private repository does not deploy it publicly. The local reader uses pinned versions of its Markdown renderer, sanitizer, and syntax highlighter.

## Run locally

```sh
python3 -m http.server 8000
# Open http://localhost:8000/ in a browser.
```

From the repository root, use Python 3.10+ and stable Rust:

```sh
python3 -m unittest discover -s tests -v
for lab in quantizer detection; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/$lab"
  "/tmp/$lab"
  rustc --edition=2021 --test "examples/$lab.rs" -o "/tmp/test-$lab"
  "/tmp/test-$lab"
done
```

The labs use only standard libraries. The license is for the original companion work, not the Cambridge textbook.
