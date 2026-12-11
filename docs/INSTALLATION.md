# Kurulum

## Gereksinimler

- Guncel kararli Rust surumu ve Cargo (<https://rustup.rs>)
- Windows / Linux / macOS
- Linux'ta `ping` komutu (`iputils-ping` paketi)

## Windows

Once <https://rustup.rs> adresinden Rust'i kur, sonra:

```powershell
git clone https://github.com/yusufiyilmaz/signal-x.git
cd signal-x
cargo run
```

## Linux / Kali

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
git clone https://github.com/yusufiyilmaz/signal-x.git
cd signal-x
cargo run
```

## Dogrulama

```bash
cargo test
cargo clippy
```
