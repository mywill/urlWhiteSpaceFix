# fixUrl

A zero-dependency Rust CLI that strips whitespace from URLs.

## Installation

### Download pre-built binary (recommended)

```bash
curl -sL https://github.com/mywill/urlWhiteSpaceFix/releases/download/latest/fixUrl-x86_64-linux.tar.gz \
  | tar xz
mv fixUrl ~/.local/bin/
```

Make sure `~/.local/bin` is in your `PATH`.

### Build from source

Requires the [Rust toolchain](https://rustup.rs/).

```bash
git clone https://github.com/mywill/urlWhiteSpaceFix.git
cd urlWhiteSpaceFix
./install.sh
```

This builds a release binary and copies it to `~/.local/bin/fixUrl`.

## Usage

### CLI argument (highest priority)

```bash
fixUrl 'https://example .com/path ?query=1'
# → https://example.com/path?query=1
```

### Piped input

```bash
echo 'https://exam ple.com' | fixUrl
# → https://example.com
```

### Clipboard (fallback)

```bash
# Reads from clipboard, cleans, prints, and copies result back
fixUrl
```

## Clipboard support

Auto-detects in order:

1. `wl-copy`/`wl-paste` (Wayland)
2. `xclip` (X11)
3. `xsel` (X11)

## Development

```bash
cargo test
cargo build --release
```
