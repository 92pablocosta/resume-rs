# resume-rs

> My resume, rewritten in Rust. Because the bottleneck was clearly performance.

## Release notes — v0.1.0

- 123% faster job application rejections in some cases.
- Improved ghosting performance.
- Full backward compatibility with previous rejections.
- Zero external dependencies.
- No unsafe Rust.

**Job offers remain an experimental feature.**

*Recruitment performance claims are satire, not measured benchmarks.*

## Build your own disappointment

Requires a Rust toolchain (Cargo and rustc).

```sh
cargo run --release
```

This actually compiles and generates a real resume in three formats:

| Output | Use |
| --- | --- |
| `dist/resume.pdf` | One-page, text-selectable resume |
| `dist/resume.html` | Responsive, printable web resume |
| `dist/resume.md` | Plain-text-friendly Markdown |

Specify another output directory with `cargo run --release -- my-output`.

Resume content lives in a typed Rust data structure in `src/main.rs`. The PDF writer uses built-in PDF fonts and the standard library; it supports ASCII resume text and deliberately rejects content that exceeds one page. The generated documents are serious; the README is not.

```sh
cargo test
cargo fmt --check
```

## About me

I'm Pablo Costa, a Python and applied AI developer interested in backend engineering, automation, and LLM integrations.

- [Portfolio](https://pablocosta.dev)
- [GitHub](https://github.com/92pablocosta)
