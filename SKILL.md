---
name: koma-source-dev
description: "Koma WASM comic source development — SDK API, macros, JSON schemas, patterns, and pitfalls. Load this when developing or reviewing Koma sources."
---

# Koma Source Development (AI Reference)

Use [AGENTS.md](AGENTS.md) for project boundaries and [the source guide](docs/WRITING_A_SOURCE.md) for the repository workflow. The [host ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md) defines the wire format.

## Before implementation

- Inspect the existing source, metadata, registry entry and upstream license. Follow [the comparison procedure](docs/WRITING_A_SOURCE.md#移植前的源码对照) before porting or changing behavior. Trace each operation from host input through the provider request to the returned data.
- Before choosing artwork or producing a candidate, each participating agent must read and follow [asset production and acceptance](docs/WRITING_A_SOURCE.md#素材制作与验收).
- For a new source use [the scaffold](docs/WRITING_A_SOURCE.md#创建与构建). Check its generated defaults against the real site. Preserve existing identities and user choices when maintaining an installed source.

## Implementation review

- Follow the [SDK macro contracts](docs/WRITING_A_SOURCE.md#what-the-macros-provide). Keep source code bounded and `no_std`. Use host imports for I/O. Avoid panics, unchecked writes, arbitrary code execution and private data in diagnostics.
- Validate the complete request, then read direct fields of `args`. Decode JSON strings before URL encoding. Read settings and negotiated features from the top level. See [request examples](docs/WRITING_A_SOURCE.md#json-request-formats).
- Check transport completion and HTTP status before parsing the decoded body. Release HTML handles even on early returns. See [HTTP](docs/WRITING_A_SOURCE.md#http-requests) and [HTML](docs/WRITING_A_SOURCE.md#html-scraping).
- Write only operation data to the payload. Escape dynamic strings, check every write and return a structured error on overflow. Use [typed chapters](docs/WRITING_A_SOURCE.md#get_chapters) for new or changed chapter parsers. Verify actual continuation order and [page resolution](docs/WRITING_A_SOURCE.md#页表与图片预载).

## Verification

Follow [the runner procedure](docs/WRITING_A_SOURCE.md#testing) using the final package. Check pagination, empty responses, unavailable content, retries, covers and representative reader pages. Compare negotiated features with the fallback path. Verify host-dependent behavior in the application within the authorized scope. Keep evidence and release notes separate as specified in [AGENTS.md](AGENTS.md).
