# 2048

A desktop [2048](https://github.com/gabrielecirulli/2048), rewritten in Rust with [Bevy](https://bevy.org) 0.20. The code is new. The written design for **v1.0.0** matches the original in every corner a desktop window can show. **This ship stops at v0.5.0.** v0.1.0 is the rules crate. v0.2.0 through v0.5.0 are tagged.

## Docs

- [Roadmap](docs/product-roadmap.md) — v0.1 through v1.0
- [Implementation](docs/implementation.md) — every step, in the original order
- [Game rules](docs/game-rules.md) — behavior the port must match
- [Architecture](docs/architecture.md) — pure rules crate plus a thin Bevy shell
- [Git workflow](docs/conventions/git-workflow.md)

## Build

On Fedora, install the [Bevy 0.20](https://bevy.org) packages, including Wayland, and a Vulkan driver. Rust is the stable toolchain in `rust-toolchain.toml`.

```
sudo dnf install gcc-c++ pkgconf libX11-devel alsa-lib-devel systemd-devel wayland-devel libxkbcommon-devel mesa-vulkan-drivers
cargo run --release
```

That builds and runs `twenty48`.

## Attribution

[Gabriele Cirulli](https://github.com/gabrielecirulli/2048) made the original 2048. This rewrite exists thanks to that game. His JavaScript and CSS stay in his repository. Our code is new, and the window thanks him and links to the original.

The repository stays private. Making it public is the v1.0.0 step, and this ship stops at v0.5.0. The license below is MIT.

## License

[MIT](LICENSE)
