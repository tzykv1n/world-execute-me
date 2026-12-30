#!/usr/bin/env sh
set -eu

REPO="tzykv1n/world-execute-me"
BIN_NAME="world-execute-me"

if [ "$(id -u)" -eq 0 ]; then
    INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"
else
    INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
fi

mkdir -p "$INSTALL_DIR"

ARCH="$(uname -m)"
OS="$(uname -s)"

if [ "$OS" != "Linux" ]; then
    echo "error: this installer targets Linux (detected: $OS). Try: cargo install --git https://github.com/$REPO"
    exit 1
fi

case "$ARCH" in
    x86_64|amd64)
        TARGET_GNU="x86_64-unknown-linux-gnu"
        TARGET_MUSL="x86_64-unknown-linux-musl"
        ;;
    aarch64|arm64)
        TARGET_GNU="aarch64-unknown-linux-gnu"
        TARGET_MUSL="aarch64-unknown-linux-musl"
        ;;
    *)
        TARGET_GNU=""
        TARGET_MUSL=""
        ;;
esac

echo "[world.execute(me);] Installing for Linux ($ARCH) into $INSTALL_DIR ..."

DOWNLOADED=0
if [ -n "$TARGET_GNU" ] && command -v curl >/dev/null 2>&1; then
    LATEST_URL="https://api.github.com/repos/$REPO/releases/latest"
    TAG="$(curl -fsSL "$LATEST_URL" 2>/dev/null | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1 || true)"
    if [ -n "$TAG" ]; then
        TMPDIR="$(mktemp -d)"
        trap 'rm -rf "$TMPDIR"' EXIT INT TERM
        for TGT in "$TARGET_GNU" "$TARGET_MUSL"; do
            ARCHIVE="world-execute-me-${TAG}-${TGT}.tar.gz"
            URL="https://github.com/$REPO/releases/download/${TAG}/${ARCHIVE}"
            if curl -fsSL "$URL" -o "$TMPDIR/$ARCHIVE" 2>/dev/null; then
                tar -xzf "$TMPDIR/$ARCHIVE" -C "$TMPDIR"
                if [ -f "$TMPDIR/$BIN_NAME" ]; then
                    install -m 755 "$TMPDIR/$BIN_NAME" "$INSTALL_DIR/$BIN_NAME"
                    DOWNLOADED=1
                    break
                fi
            fi
        done
    fi
fi

if [ "$DOWNLOADED" -eq 0 ]; then
    if command -v cargo >/dev/null 2>&1; then
        echo "[world.execute(me);] Building from source via cargo..."
        cargo install --git "https://github.com/$REPO" --force
        CARGO_BIN="${CARGO_HOME:-$HOME/.cargo}/bin/$BIN_NAME"
        if [ -f "$CARGO_BIN" ] && [ "$INSTALL_DIR" != "${CARGO_HOME:-$HOME/.cargo}/bin" ]; then
            ln -sf "$CARGO_BIN" "$INSTALL_DIR/$BIN_NAME"
        fi
    else
        echo "error: could not download prebuilt binary and 'cargo' is not installed."
        echo "Install Rust via https://rustup.rs and run: cargo install --git https://github.com/$REPO"
        exit 1
    fi
fi

ln -sf "$INSTALL_DIR/$BIN_NAME" "$INSTALL_DIR/world.execute"
ln -sf "$INSTALL_DIR/$BIN_NAME" "$INSTALL_DIR/GodDrinksJava"
ln -sf "$INSTALL_DIR/$BIN_NAME" "$INSTALL_DIR/world.execute(me)"

# Configure interactive zsh/bash so `world.execute(me)` runs directly as a function taking an argument (zero substitution!)
ZSHRC="$HOME/.zshrc"
if [ -f "$ZSHRC" ] && ! grep -q '# >>> world.execute(me) >>>' "$ZSHRC"; then
    cat >> "$ZSHRC" <<'EOF'

# >>> world.execute(me) >>>
world.execute() {
    local subj="${1:-me}"
    shift 2>/dev/null || true
    command world-execute-me --subject "$subj" "$@"
}
_world_execute_accept_line() {
    if [[ "$BUFFER" =~ '^[[:space:]]*world\.execute\(([^)]*)\);?[[:space:]]*(.*)$' ]]; then
        local arg="${match[1]}"
        local rest="${match[2]}"
        [[ -z "$arg" ]] && arg="me"
        print -s -- "$BUFFER"
        print ""
        if [[ -n "$rest" ]]; then
            eval "world.execute ${(q)arg} ${rest}" </dev/tty >/dev/tty
        else
            world.execute "$arg" </dev/tty >/dev/tty
        fi
        BUFFER=""
        zle reset-prompt
        return 0
    fi
    zle .accept-line
}
zle -N accept-line _world_execute_accept_line
# <<< world.execute(me) <<<
EOF
    echo "✔ Added \`world.execute()\` function & hook to $ZSHRC"
fi

BASHRC="$HOME/.bashrc"
if [ -f "$BASHRC" ] && ! grep -q '# >>> world.execute(me) >>>' "$BASHRC"; then
    cat >> "$BASHRC" <<'EOF'

# >>> world.execute(me) >>>
world.execute() {
    local subj="${1:-me}"
    shift 2>/dev/null || true
    command world-execute-me --subject "$subj" "$@"
}
if [[ $- == *i* ]]; then
    _world_execute_bash_enter() {
        local _we_re='^[[:space:]]*world\.execute\(([^)]*)\);?[[:space:]]*(.*)$'
        if [[ "$READLINE_LINE" =~ $_we_re ]]; then
            local arg="${BASH_REMATCH[1]}"
            local rest="${BASH_REMATCH[2]}"
            [[ -z "$arg" ]] && arg="me"
            history -s -- "$READLINE_LINE"
            printf '\n'
            eval "world.execute $(printf '%q' "$arg") $rest"
            READLINE_LINE=""
            READLINE_POINT=0
        fi
    }
    bind -x '"\C-x\C-w": _world_execute_bash_enter'
    bind '"\C-m": "\C-x\C-w\C-j"'
fi
# <<< world.execute(me) <<<
EOF
    echo "✔ Added \`world.execute()\` function & hook to $BASHRC"
fi

echo ""
echo "✔ Installed:"
echo "  - $INSTALL_DIR/world.execute(me)"
echo "  - $INSTALL_DIR/world.execute"
echo "  - $INSTALL_DIR/world-execute-me"
echo "  - $INSTALL_DIR/GodDrinksJava"
echo ""
echo "Next steps:"
echo "  1. Reload shell: source ~/.zshrc  (or source ~/.bashrc)"
echo "  2. Ensure runtime audio/notify tools are installed (e.g. ffmpeg, pipewire-utils, libnotify)"
echo "  3. Optional offline vocals: world.execute(me) --setup-voice"
echo "  4. Launch: world.execute(me)  (or pass --audio ~/Downloads/world.execute_me.mp3)"
