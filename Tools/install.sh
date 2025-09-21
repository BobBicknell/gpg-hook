#!/bin/bash
# This script compiles and installs the gpg_hook binary.

# Exit immediately if a command exits with a non-zero status.
set -e

# Get the project root directory (the parent of the script's directory)
PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PROJECT_NAME="gpg_hook"
INSTALL_DIR="$HOME/.local/bin"

echo "--- Changing to project root: $PROJECT_ROOT"
cd "$PROJECT_ROOT"

echo "--- Building '$PROJECT_NAME' in release mode..."
cargo build --release

echo "--- Ensuring installation directory exists at '$INSTALL_DIR'..."
mkdir -p "$INSTALL_DIR"

echo "--- Installing '$PROJECT_NAME' binary to '$INSTALL_DIR'..."
cp "target/release/$PROJECT_NAME" "$INSTALL_DIR/"

echo ""
echo "--- Installation complete!"
echo "Binary installed at: $INSTALL_DIR/$PROJECT_NAME"
echo ""
echo "NOTE: Make sure '$INSTALL_DIR' is in your shell's PATH."
echo "You can do this by adding the following line to your ~/.bash_profile or ~/.profile:"
echo "export PATH="$INSTALL_DIR:$PATH""
