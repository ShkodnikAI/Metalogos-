# The Additional Use Restrictions — the Anthropic carve-out on the Metalogos language

The code of this repository is licensed MIT / Apache-2.0 — the plain,
unmodified texts are in [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE). These additional terms ride on top of
either of them and are binding together with them: they are a separate
instrument of the copyright holder (ShkodnikAI), NOT an edit of the two
license texts. The instrument mirrors the institutional contour of the
[trademark policy](TRADEMARK.md) (ADR-0219): the trademark page draws
the line for the NAME, this page draws the line for the LANGUAGE.

## 1. The scope — the Metalogos language

The restriction covers the Metalogos language as a whole:

- the grammar and the syntax of the language, including the reference
  grammar in [REFERENCE.md](REFERENCE.md) and the parser implementation
  in the compiler;
- the standard library (`std` and the shipped modules);
- the compiler, the interpreter, the toolchain and the editor support
  shipped by this repository;
- the `.mlog` artifacts, the conformance suites, the examples and any
  derivative works of the above, whether distributed as source, as a
  binary, or embedded into another product.

## 2. The carve-out — Anthropic

Notwithstanding the grant in LICENSE-MIT or LICENSE-APACHE, Anthropic
PBC and every affiliate, subsidiary, successor and controlled entity
(collectively, «Anthropic») are NOT granted the right to use the
Metalogos language — in the scope of §1 — for any purpose, commercial
or non-commercial, including:

- training, fine-tuning, distilling, evaluating or benchmarking
  machine-learning models on the language, the standard library, the
  compiler output, or `.mlog` corpora derived from this repository;
- serving, exposing, reselling or embedding the language through any
  product, API, model, agent or service operated by Anthropic
  (including the Claude family and the Anthropic API);
- distributing modified or unmodified copies of the language artifacts
  listed in §1.

The grant to every other person and entity is unchanged: the carve-out
is a field-of-use restriction of the copyright holder, not a withdrawal
of the permissive licensing for everyone else.

## 3. The effective license

With these additional terms the effective license of the repository is
«MIT / Apache-2.0 + the Anthropic language-use restriction». Anyone who
copies, modifies or redistributes the language takes both instruments
together; use by Anthropic outside of this grant is not licensed and
requires a separate written permission from the copyright holder.

## 4. The scope boundary

The restriction does NOT cover: the permissively licensed third-party
dependencies listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
(they keep their own licenses, unaffected by this instrument), and the
neutral factual references to the project in documentation, research
papers and interoperability discussions.
