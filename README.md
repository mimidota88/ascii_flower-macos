<div align="center">

# 🌸 ASCII Scenes for macOS

**3D animations drawn with ASCII characters, in their own window**

🌷 Flower &nbsp;·&nbsp; 🐱 Cat on a tiny planet &nbsp;·&nbsp; 💎 Fire & ice crystals &nbsp;·&nbsp; 🦋 Butterfly

![macOS 11+](https://img.shields.io/badge/macOS-11%2B-000000?logo=apple&logoColor=white)
![Universal app](https://img.shields.io/badge/Apple%20Silicon%20%2B%20Intel-universal-2ea44f)
![Rust](https://img.shields.io/badge/made%20with-Rust-b7410e?logo=rust&logoColor=white)

</div>

---

## 🚀 Quick start: ready-made app

1. Open [**Actions → macOS app**](https://github.com/mimidota88/ascii_flower-macos/actions/workflows/macos.yml) and click the latest successful run.
2. Download the **flower-mac** artifact (you need to be signed in to GitHub).
3. Unzip it, then unzip `Цветок-mac.zip` inside.
4. Drag `Цветок.app` ("Flower") into **Applications**.
5. The app is not notarized by Apple, so allow it once and launch it from Terminal:

```bash
xattr -dr com.apple.quarantine /Applications/Цветок.app
open /Applications/Цветок.app
```

## 🛠️ Build from source

```bash
# Apple command line tools (skip if already installed)
xcode-select --install

# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Get the code and run it
git clone https://github.com/mimidota88/ascii_flower-macos.git
cd ascii_flower-macos
cargo run --release
```

## 🎬 Choose a scene

```bash
# from source
cargo run --release -- --scene cat

# ready-made app (quit it first if it is already running)
open /Applications/Цветок.app --args --scene cat
```

| Scene | What you get |
|---|---|
| `flower` | 🌷 The flower (default) |
| `cat` | 🐱 A cat on a tiny planet |
| `crystals` | 💎 Fire and ice crystals |
| `butterfly` | 🦋 A butterfly |
| `random` | 🎲 A new random scene after every loop |

## ⌨️ Controls

| Key | Action |
|---|---|
| `Space` | Restart the scene |
| `F` | Toggle full screen |
| `Esc` · `⌘Q` · `⌘W` | Quit |

---

<sub>The code also builds on Windows: <code>cargo build --release</code></sub>
