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

2048 was created by [Gabriele Cirulli](https://github.com/gabrielecirulli/2048) and is MIT licensed. This project reimplements the rules and the familiar board. It does not copy the original JavaScript or CSS.

## License

[MIT](LICENSE)
