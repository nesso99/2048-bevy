# 2048

A desktop [2048](https://github.com/gabrielecirulli/2048), rewritten in Rust with [Bevy](https://bevy.org) 0.20. The code is new. **v1.0.0** matches the original in every corner a desktop window can show: rules, copy, layout, type, color, motion, and the odd edge cases. The version steps are how the rewrite gets there.

The crate is not in the tree yet. [v0.1](docs/product-roadmap.md) adds it. Until then this repository is the plan: rules, architecture, roadmap, and git workflow.

## Docs

- [Roadmap](docs/product-roadmap.md) — v0.1 through v1.0
- [Implementation](docs/implementation.md) — every step, in the original order
- [Game rules](docs/game-rules.md) — behavior the port must match
- [Architecture](docs/architecture.md) — pure rules crate plus a thin Bevy shell
- [Git workflow](docs/conventions/git-workflow.md)

## Attribution

[Gabriele Cirulli](https://github.com/gabrielecirulli/2048) made the original 2048. This rewrite exists thanks to that game. His JavaScript and CSS stay in his repository. Our code is new, and the window thanks him and links to the original.

The repository stays private until v1.0.0 is tagged. After that tag it becomes public under the MIT license below.

## License

[MIT](LICENSE)
