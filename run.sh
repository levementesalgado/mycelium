#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
JAVA_BIN="${JAVA:-java}"
if ! command -v "$JAVA_BIN" >/dev/null 2>&1; then
  if [ -x "$HOME/workspace/toolchains/jdk27/bin/java" ]; then
    JAVA_BIN="$HOME/workspace/toolchains/jdk27/bin/java"
  else
    echo "Java 17 ou maior nao encontrado. Rode ./setup.sh para ver dependencias." >&2
    exit 1
  fi
fi
if [ "${1:-}" = "screenshot" ]; then
  mkdir -p docs/amostras
  exec "$JAVA_BIN" -Djava.awt.headless=true swing/MyceliumSwing.java --screenshot "${2:-docs/amostras/swing-metal.png}" "${3:-}"
fi
if [ ! -x target/release/mycelium-net ]; then
  cargo build --release
fi
export MYCELIUM_BIN="$PWD/target/release/mycelium-net"
exec "$JAVA_BIN" swing/MyceliumSwing.java "$@"
