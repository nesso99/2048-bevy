# 2048

A desktop [2048](https://github.com/gabrielecirulli/2048) written in Rust with [Bevy](https://bevy.org) 0.20. Same rules as Gabriele Cirulli’s game: a 4×4 board, slide to merge equal tiles, first 2048 wins, and you can keep playing.

The crate is not in the tree yet. [v0.1](docs/product-roadmap.md) adds it. Until then this repository is the plan: rules, architecture, roadmap, and git workflow.

## Docs

- [Roadmap](docs/product-roadmap.md) — v0.1 through v1.0
- [Game rules](docs/game-rules.md) — behavior the port must match
- [Architecture](docs/architecture.md) — pure rules crate plus a thin Bevy shell
- [Git workflow](docs/conventions/git-workflow.md)

## Attribution

2048 was created by [Gabriele Cirulli](https://github.com/gabrielecirulli/2048) and is MIT licensed. This project reimplements the rules and the familiar board. It does not copy the original JavaScript or CSS.

## License

[MIT](LICENSE)
