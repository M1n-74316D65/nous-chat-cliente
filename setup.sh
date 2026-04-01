#!/bin/bash

# Setup script for Nous Chat Desktop

set -e

echo "Setting up Nous Chat Desktop..."

# Check prerequisites
echo "Checking prerequisites..."

if ! command -v node &> /dev/null; then
    echo "Error: Node.js is not installed. Please install Node.js 18+ from https://nodejs.org/"
    exit 1
fi

if ! command -v rustc &> /dev/null; then
    echo "Error: Rust is not installed. Please install Rust from https://rustup.rs/"
    exit 1
fi

if ! command -v cargo &> /dev/null; then
    echo "Error: Cargo is not installed. Please install Rust from https://rustup.rs/"
    exit 1
fi

# Install Tauri CLI globally if not present
if ! command -v tauri &> /dev/null; then
    echo "Installing Tauri CLI..."
    cargo install tauri-cli
fi

# Install dependencies
echo "Installing Node.js dependencies..."
npm install

# Install Rust dependencies
echo "Installing Rust dependencies..."
cd src-tauri
cargo fetch
cd ..

echo ""
echo "Setup complete!"
echo ""
echo "To run in development mode:"
echo "  npm run tauri:dev"
echo ""
echo "To build for production:"
echo "  npm run tauri:build"
echo ""
echo "For platform-specific builds:"
echo "  npm run tauri:build -- --target universal-apple-darwin  # macOS"
echo "  npm run tauri:build                                      # Windows/Linux"
