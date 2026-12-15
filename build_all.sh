#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

DIST_DIR="$SCRIPT_DIR/dist"
HOST_OS="$(uname -s)"
HOST_ARCH="$(uname -m)"

usage() {
    cat <<'EOF'
Використання: ./build_all.sh [TARGET]

TARGET:
  all       Збірка для macOS, Linux та Windows (за замовчуванням)
  macos     Збірка для macOS (x86_64 / arm64)
  linux     Збірка для Linux (x86_64-unknown-linux-gnu)
  windows   Збірка для Windows (x86_64-pc-windows-gnu / msvc)
  -h,--help Показати цю довідку

Результати зберігаються у ./dist/ разом із SHA256SUMS.txt.
EOF
}

MODE="${1:-all}"
case "$MODE" in
    -h|--help)
        usage
        exit 0
        ;;
    all|macos|linux|windows)
        ;;
    *)
        echo "Помилка: невідомий таргет '$MODE'." >&2
        usage >&2
        exit 1
        ;;
esac

mkdir -p "$DIST_DIR"
BUILT_FILES=()

has_target() {
    rustup target list --installed | grep -qx "$1"
}

ensure_target() {
    local triple="$1"
    if has_target "$triple"; then
        return 0
    fi
    echo "  [*] Додавання Rust-таргета $triple..."
    rustup target add "$triple" >/dev/null 2>&1 || return 1
}

package_artifact() {
    local src="$1"
    local dest_name="$2"
    local dest="$DIST_DIR/$dest_name"
    cp "$src" "$dest"
    if command -v upx >/dev/null 2>&1; then
        upx --best --lzma --force-overwrite "$dest" >/dev/null 2>&1 || true
    fi
    BUILT_FILES+=("$dest_name")
    local bytes
    bytes=$(stat -c%s "$dest" 2>/dev/null || stat -f%z "$dest")
    echo "  [+] Готово: dist/$dest_name ($bytes байт)"
}

build_macos() {
    echo "=== [macOS] ==="
    if [ "$HOST_OS" != "Darwin" ]; then
        echo "  [!] Збірка macOS з $HOST_OS не підтримується нативно (потрібен macOS SDK або osxcross)."
        [ "$MODE" = "macos" ] && return 1 || return 0
    fi

    local host_triple="x86_64-apple-darwin"
    local host_name="md2docx-macos-x86_64"
    local alt_triple="aarch64-apple-darwin"
    local alt_name="md2docx-macos-arm64"
    if [ "$HOST_ARCH" = "arm64" ]; then
        host_triple="aarch64-apple-darwin"
        host_name="md2docx-macos-arm64"
        alt_triple="x86_64-apple-darwin"
        alt_name="md2docx-macos-x86_64"
    fi

    ensure_target "$host_triple"
    echo "  [*] Компіляція $host_triple..."
    cargo build --release --target "$host_triple"
    package_artifact "target/$host_triple/release/md2docx" "$host_name"

    if ensure_target "$alt_triple"; then
        echo "  [*] Компіляція $alt_triple..."
        cargo build --release --target "$alt_triple"
        package_artifact "target/$alt_triple/release/md2docx" "$alt_name"
    else
        echo "  [!] Пропуск $alt_triple (таргет недоступний; встановіть: rustup target add $alt_triple)"
    fi
}

build_linux() {
    echo "=== [Linux] ==="
    local triple="x86_64-unknown-linux-gnu"
    local out_name="md2docx-linux-x86_64"

    if [ "$HOST_OS" = "Linux" ]; then
        ensure_target "$triple"
        echo "  [*] Нативна компіляція $triple..."
        cargo build --release --target "$triple"
        package_artifact "target/$triple/release/md2docx" "$out_name"
        return 0
    fi

    if command -v cargo-zigbuild >/dev/null 2>&1 && command -v zig >/dev/null 2>&1; then
        ensure_target "$triple"
        echo "  [*] Крос-компіляція через cargo-zigbuild ($triple)..."
        cargo zigbuild --release --target "$triple"
        package_artifact "target/$triple/release/md2docx" "$out_name"
    elif command -v cross >/dev/null 2>&1; then
        echo "  [*] Крос-компіляція через cross ($triple)..."
        cross build --release --target "$triple"
        package_artifact "target/$triple/release/md2docx" "$out_name"
    else
        echo "  [!] Пропуск Linux: для крос-збірки з $HOST_OS встановіть 'zig + cargo-zigbuild' або 'cross':"
        echo "      brew install zig && cargo install cargo-zigbuild"
        [ "$MODE" = "linux" ] && return 1 || return 0
    fi
}

build_windows() {
    echo "=== [Windows] ==="
    local triple="x86_64-pc-windows-gnu"
    local out_name="md2docx-windows-x86_64.exe"

    case "$HOST_OS" in
        MINGW*|MSYS*|CYGWIN*)
            triple="x86_64-pc-windows-msvc"
            ensure_target "$triple"
            echo "  [*] Нативна компіляція $triple..."
            cargo build --release --target "$triple"
            package_artifact "target/$triple/release/md2docx.exe" "$out_name"
            return 0
            ;;
    esac

    if command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
        ensure_target "$triple"
        echo "  [*] Крос-компіляція через mingw-w64 ($triple)..."
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
            cargo build --release --target "$triple"
        package_artifact "target/$triple/release/md2docx.exe" "$out_name"
    elif command -v cargo-zigbuild >/dev/null 2>&1 && command -v zig >/dev/null 2>&1; then
        ensure_target "$triple"
        echo "  [*] Крос-компіляція через cargo-zigbuild ($triple)..."
        cargo zigbuild --release --target "$triple"
        package_artifact "target/$triple/release/md2docx.exe" "$out_name"
    elif command -v cross >/dev/null 2>&1; then
        echo "  [*] Крос-компіляція через cross ($triple)..."
        cross build --release --target "$triple"
        package_artifact "target/$triple/release/md2docx.exe" "$out_name"
    else
        echo "  [!] Пропуск Windows: для крос-збірки з $HOST_OS встановіть 'mingw-w64', 'zig + cargo-zigbuild' або 'cross':"
        echo "      brew install mingw-w64"
        [ "$MODE" = "windows" ] && return 1 || return 0
    fi
}

case "$MODE" in
    macos)   build_macos ;;
    linux)   build_linux ;;
    windows) build_windows ;;
    all)
        build_macos
        build_linux
        build_windows
        ;;
esac

if [ "${#BUILT_FILES[@]}" -gt 0 ]; then
    echo "=== [SHA256] ==="
    (
        cd "$DIST_DIR"
        if command -v shasum >/dev/null 2>&1; then
            shasum -a 256 "${BUILT_FILES[@]}" > SHA256SUMS.txt
        elif command -v sha256sum >/dev/null 2>&1; then
            sha256sum "${BUILT_FILES[@]}" > SHA256SUMS.txt
        fi
    )
    if [ -f "$DIST_DIR/SHA256SUMS.txt" ]; then
        cat "$DIST_DIR/SHA256SUMS.txt"
    fi
fi
