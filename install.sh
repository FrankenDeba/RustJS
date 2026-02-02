#!/bin/bash
# RustJS Installation Script

set -e

REPO="rustjs/rustjs"
VERSION="0.1.0"
INSTALL_DIR="/usr/local/bin"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}Installing RustJS v${VERSION}...${NC}"

# Detect OS and architecture
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)

if [ "$ARCH" = "x86_64" ]; then
    ARCH="amd64"
elif [ "$ARCH" = "aarch64" ]; then
    ARCH="arm64"
fi

# Determine binary name
case "$OS" in
    linux)
        BINARY="rustjs-linux-${ARCH}.tar.gz"
        ;;
    darwin)
        BINARY="rustjs-darwin-${ARCH}.tar.gz"
        ;;
    mingw*|msys*|cygwin*)
        BINARY="rustjs-windows-${ARCH}.zip"
        ;;
    *)
        echo -e "${RED}Unsupported OS: $OS${NC}"
        exit 1
        ;;
esac

# Download URL
URL="https://github.com/${REPO}/releases/download/v${VERSION}/${BINARY}"

echo -e "${YELLOW}Downloading from: $URL${NC}"

# Create temp directory
TMP_DIR=$(mktemp -d)
trap "rm -rf $TMP_DIR" EXIT

# Download
cd "$TMP_DIR"
if command -v curl &> /dev/null; then
    curl -L -o "$BINARY" "$URL" || {
        echo -e "${RED}Failed to download. Building from source instead...${NC}"
        exit 1
    }
elif command -v wget &> /dev/null; then
    wget -O "$BINARY" "$URL" || {
        echo -e "${RED}Failed to download. Building from source instead...${NC}"
        exit 1
    }
else
    echo -e "${RED}Neither curl nor wget found. Please install one of them.${NC}"
    exit 1
fi

# Extract
echo -e "${YELLOW}Extracting...${NC}"
if [[ "$BINARY" == *.tar.gz ]]; then
    tar -xzf "$BINARY"
else
    unzip -q "$BINARY"
fi

# Install
echo -e "${YELLOW}Installing to $INSTALL_DIR...${NC}"
if [ -w "$INSTALL_DIR" ]; then
    mv rustjs "$INSTALL_DIR/"
else
    sudo mv rustjs "$INSTALL_DIR/"
fi

# Verify
if command -v rustjs &> /dev/null; then
    echo -e "${GREEN}✓ RustJS installed successfully!${NC}"
    echo -e "${GREEN}  Version: $(rustjs --version)${NC}"
    echo ""
    echo "Usage:"
    echo "  rustjs -e '2 + 2'       # Evaluate expression"
    echo "  rustjs script.js        # Run file"
    echo "  rustjs                  # Start REPL"
else
    echo -e "${RED}✗ Installation failed${NC}"
    exit 1
fi
