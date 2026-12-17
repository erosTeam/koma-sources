# Contributing to Koma Sources

For an independent package, start with the [Koma authoring guide](https://github.com/honjow/Koma/blob/master/docs/source-package-sdk.md) and [offline example](https://github.com/honjow/Koma/tree/master/examples/offline-source). The [runtime ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md) defines the host contract. The steps below apply to this repository.

## Adding or fixing a source

1. Keep the pull request focused on one source. Before porting, follow the [upstream comparison procedure](docs/WRITING_A_SOURCE.md#移植前的源码对照). Record the upstream revision, behavior differences, attribution and applicable licenses in the source directory.
2. Follow [setup and packaging](docs/WRITING_A_SOURCE.md#创建与构建) for Rust prerequisites, scaffolding, registry entries and lockfile updates. For an existing source, edit its crate in place. Preserve stable IDs, settings and reading order.
3. Use the [Rust SDK](sdk/README.md) and [operation examples](docs/WRITING_A_SOURCE.md#json-response-formats). Declare only implemented capabilities. Keep credentials out of settings, logs and fixtures.
4. Provide a verified frontend homepage and [review the actual icon](docs/WRITING_A_SOURCE.md#素材制作与验收). Keep license and notice files alongside the source. The builder includes them in a separate delivery archive. Only the `.koma` file is imported through Koma’s source manager.
5. [Exercise the packaged module](docs/WRITING_A_SOURCE.md#testing) and verify the affected paths in Koma, including failure and retry behavior. Report what was checked and any missing coverage without posting private data. The [CI workflow](.github/workflows/ci.yml) checks builds and metadata offline and cannot verify live site behavior.
6. Include relevant workspace and registry changes, source documentation and [release notes](docs/WRITING_A_SOURCE.md#书源更新日志) for user-visible changes. Check the entry in the [source catalogue](sources/README.md).

For optional image plugins, use the [plugin author guide](image-rules/plugins/README.md). For coding agents, see the [repository instructions](AGENTS.md) and [development reference](SKILL.md).
