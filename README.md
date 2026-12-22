# undertone

Local dictation for MacOS. Running on device.

## Development

Needs an Apple Silicon Mac, Rust, Node, pnpm, and the Xcode Command Line Tools.

```sh
pnpm install
pnpm tauri dev
```

Checks CI runs, from the repo root:

```sh
pnpm build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```
