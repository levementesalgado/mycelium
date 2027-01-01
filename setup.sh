#!/bin/sh
set -eu
echo "Dependencias mycelium: Rust estavel, Java 17 ou maior, R opcional, libhdf5 opcional, libudev opcional para serial."
echo "Este script nao instala nada e nao usa sudo escondido."
if [ "${1:-}" = "--install" ]; then
  echo "Instalacao pedida explicitamente. Comandos sugeridos, revise antes:"
  echo "  rustup toolchain install stable"
  echo "  Debian/Ubuntu: sudo apt install default-jdk r-base libhdf5-dev libudev-dev pkg-config"
  echo "  Gentoo: emerge dev-lang/rust-bin virtual/jdk dev-lang/R sci-libs/hdf5 virtual/libudev"
  echo "Nada foi executado por este script."
  exit 0
fi
command -v cargo >/dev/null 2>&1 && cargo --version || echo "cargo ausente"
command -v java >/dev/null 2>&1 && java -version || echo "java ausente no PATH"
command -v Rscript >/dev/null 2>&1 && Rscript --version || echo "Rscript ausente, scripts R nao executados aqui"
