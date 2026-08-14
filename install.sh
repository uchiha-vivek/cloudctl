#!/bin/sh
# cloudctl installer for Linux and macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/uchiha-vivek/cloudctl/main/install.sh | sh
#
# Environment overrides:
#   CLOUDCTL_VERSION      version to install, e.g. 0.1.0 (default: latest release)
#   CLOUDCTL_INSTALL_DIR  install directory (default: /usr/local/bin, else ~/.local/bin)
#
# POSIX sh on purpose — this has to run under dash on Debian and under the
# older bash that ships with macOS, so no bashisms.

set -eu

REPO="uchiha-vivek/cloudctl"
BIN="cloudctl"

err() { printf 'error: %s\n' "$1" >&2; exit 1; }
info() { printf '%s\n' "$1"; }

need() { command -v "$1" >/dev/null 2>&1 || err "'$1' is required but not installed"; }

need tar
if command -v curl >/dev/null 2>&1; then
  fetch() { curl -fsSL "$1" -o "$2"; }
  fetch_stdout() { curl -fsSL "$1"; }
elif command -v wget >/dev/null 2>&1; then
  fetch() { wget -qO "$2" "$1"; }
  fetch_stdout() { wget -qO- "$1"; }
else
  err "either curl or wget is required"
fi

# --- target triple -----------------------------------------------------------
os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
  Linux)  os_part="unknown-linux-musl" ;;
  Darwin) os_part="apple-darwin" ;;
  *)      err "unsupported operating system: $os (Windows users: use install.ps1)" ;;
esac

case "$arch" in
  x86_64|amd64)  arch_part="x86_64" ;;
  aarch64|arm64) arch_part="aarch64" ;;
  *)             err "unsupported architecture: $arch" ;;
esac

target="${arch_part}-${os_part}"

# --- version -----------------------------------------------------------------
version="${CLOUDCTL_VERSION:-}"
if [ -z "$version" ]; then
  info "Resolving latest release..."
  # Parsing the API response with sed avoids requiring jq on a fresh machine.
  version="$(fetch_stdout "https://api.github.com/repos/${REPO}/releases/latest" \
    | sed -n 's/.*"tag_name": *"v\{0,1\}\([^"]*\)".*/\1/p' | head -n1)"
  [ -n "$version" ] || err "could not determine the latest release; set CLOUDCTL_VERSION"
fi
version="${version#v}"

# --- install directory -------------------------------------------------------
install_dir="${CLOUDCTL_INSTALL_DIR:-}"
if [ -z "$install_dir" ]; then
  if [ -w /usr/local/bin ] 2>/dev/null; then
    install_dir="/usr/local/bin"
  else
    install_dir="${HOME}/.local/bin"
  fi
fi

# --- download ----------------------------------------------------------------
stage="${BIN}-v${version}-${target}"
asset="${stage}.tar.gz"
base="https://github.com/${REPO}/releases/download/v${version}"

tmp="$(mktemp -d)"
# Leaving a half-extracted tree behind on failure is worse than no install.
trap 'rm -rf "$tmp"' EXIT INT TERM

info "Downloading ${BIN} v${version} for ${target}..."
fetch "${base}/${asset}" "${tmp}/${asset}" \
  || err "no release asset ${asset} — check that v${version} builds for ${target}"

# --- verify ------------------------------------------------------------------
if fetch "${base}/SHA256SUMS" "${tmp}/SHA256SUMS" 2>/dev/null; then
  expected="$(sed -n "s/^\([0-9a-f]\{64\}\) [ *]\{0,1\}${asset}$/\1/p" "${tmp}/SHA256SUMS" | head -n1)"
  if [ -n "$expected" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
      actual="$(sha256sum "${tmp}/${asset}" | cut -d' ' -f1)"
    elif command -v shasum >/dev/null 2>&1; then
      actual="$(shasum -a 256 "${tmp}/${asset}" | cut -d' ' -f1)"
    else
      actual=""
    fi
    if [ -n "$actual" ]; then
      [ "$actual" = "$expected" ] || err "checksum mismatch for ${asset} (expected ${expected}, got ${actual})"
      info "Checksum verified."
    fi
  fi
fi

# --- install -----------------------------------------------------------------
tar -xzf "${tmp}/${asset}" -C "$tmp"
[ -f "${tmp}/${stage}/${BIN}" ] || err "archive did not contain ${BIN}"

mkdir -p "$install_dir" 2>/dev/null || true
if [ -w "$install_dir" ]; then
  install -m 755 "${tmp}/${stage}/${BIN}" "${install_dir}/${BIN}"
elif command -v sudo >/dev/null 2>&1; then
  info "Elevating with sudo to write to ${install_dir}..."
  sudo install -m 755 "${tmp}/${stage}/${BIN}" "${install_dir}/${BIN}"
else
  err "${install_dir} is not writable and sudo is unavailable; set CLOUDCTL_INSTALL_DIR"
fi

info "Installed ${BIN} v${version} to ${install_dir}/${BIN}"

case ":${PATH}:" in
  *":${install_dir}:"*) "${install_dir}/${BIN}" version ;;
  *) info ""
     info "WARNING: ${install_dir} is not on your PATH. Add it with:"
     info "  export PATH=\"${install_dir}:\$PATH\"" ;;
esac
