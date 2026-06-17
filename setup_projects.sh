#!/bin/bash

echo "Starting environment setup for Rust projects..."

# 1. Install Rust if it is not installed
if ! command -v cargo &> /dev/null
then
    echo "Rust/Cargo could not be found. Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
else
    echo "Rust is already installed. Moving to the next step."
fi

# 2. Install system dependencies (Ubuntu/Debian based example)
echo "Installing system dependencies..."
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libssl-dev

# 3. Create Log Analyzer Project
echo "Creating Ultra-Fast Log Analyzer..."
cargo new log_analyzer
cd log_analyzer
cargo add rayon
cargo add regex
cd ..

# 4. Create R-Encryptor Project
echo "Creating R-Encryptor..."
cargo new r_encryptor
cd r_encryptor
cargo add aes-gcm
cargo add rand
cargo add rayon
cargo add walkdir
cd ..

# 5. Create Image Optimizer Project
echo "Creating Multi-Format Image Optimizer..."
cargo new image_optimizer
cd image_optimizer
cargo add image
cargo add rayon
cargo add walkdir
cd ..

echo "All projects have been initialized successfully!"
echo "You can now paste the Rust codes into the respective src/main.rs files."