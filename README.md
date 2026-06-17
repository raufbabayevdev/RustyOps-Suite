# 🚀 RustyOps-Suite
**Blazing Fast, Parallel, and Memory-Safe CLI Utilities Written in Rust**

[![Rust](https://img.shields.io/badge/rust-v1.70%2B-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)

Welcome to **RustyOps-Suite**! This repository contains a collection of highly optimized, production-ready CLI tools designed to make daily system operations, file management, and log analysis ridiculously fast. 

Powered by **Rust** and **Rayon** (for fearless concurrency), these tools utilize your CPU to its absolute maximum.

---

## 🛠️ Included Tools

### 1. 🕵️‍♂️ Ultra-Fast Log Analyzer (`log_analyzer`)
A memory-efficient log scanner that parses massive log files in seconds, instantly identifying critical issues (`ERROR`, `WARN`, `FATAL`). It uses buffered reading to prevent RAM bottlenecks.

### 2. 🔐 R-Encryptor (`r_encryptor`)
A military-grade parallel file encryptor and back-up tool. It uses **AES-256-GCM** to securely encrypt entire directories concurrently. It leaves your original files intact while generating `.enc` secured backups.

### 3. 🖼️ Multi-Format Image Optimizer (`image_optimizer`)
Bulk image resizer and optimizer supporting JPG, PNG, and WebP. It processes hundreds of images in parallel, standardizing dimensions and significantly reducing file sizes without sacrificing quality.

---

## ⚡ Quick Start

We have provided a unified shell script to set up your environment, install Rust (if needed), and initialize all sub-projects with their dependencies automatically.

### Installation
```bash
# Clone the repository
git clone [https://github.com/YOUR_USERNAME/RustyOps-Suite.git](https://github.com/YOUR_USERNAME/RustyOps-Suite.git)
cd RustyOps-Suite

# Run the setup script
bash setup_projects.sh

```

### Usage Examples

**Log Analyzer:**

```bash
cd log_analyzer
cargo run --release -- /path/to/server.log

```

**R-Encryptor:**

```bash
cd r_encryptor
cargo run --release -- /path/to/secret_folder

```

*(Note: Save the HEX key printed in the terminal!)*

**Image Optimizer:**

```bash
cd image_optimizer
cargo run --release -- /path/to/raw_images /path/to/optimized_images

```

---

## 🧠 Why RustyOps-Suite?

* **Zero-Cost Abstractions:** Runs as fast as C/C++, but with memory safety.
* **Multi-Threading:** Utilizes all CPU cores automatically via Rayon.
* **Lightweight:** No heavy runtimes (like JVM or Node.js) required. Just compile to a single binary and run.

## 🤝 Contributing

Contributions, issues, and feature requests are welcome! Feel free to check the [issues page](https://www.google.com/search?q=https://github.com/YOUR_USERNAME/RustyOps-Suite/issues).

## 📝 License

This project is [MIT](https://www.google.com/search?q=LICENSE) licensed.

```
