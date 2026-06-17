# egui drag square demo

Small `eframe`/`egui` demo that renders a green square following the cursor.

Inspired by https://x.com/rsms/status/2067139891264409851

## Video

![Demo on Linux](demo.mp4)

If you stop at some frames, you can see the cursor and box positions do not align:

![Frame crop](frame.png)

Next are instructions for replication.

## Prerequisites

- Rust (via `rustup`)
- Cargo (installed with Rust)
- Optional for web: [Trunk](https://trunkrs.dev/)

## 1) Install Rust

If you do not already have Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Restart your shell, then verify:

```bash
rustc --version
cargo --version
```

## 2) Clone and enter the project

```bash
git clone <your-repo-url> egui-cursor
cd egui-cursor
```

## 3) Run native desktop app

```bash
cargo run --release
```

## 4) Run in the browser (WASM)

Install the wasm target and Trunk:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

Start the web dev server:

```bash
trunk serve --port 8000 --release
```

Open the printed local URL in your browser.
