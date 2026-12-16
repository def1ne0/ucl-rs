# ucl-rs

> A CLI tool that validates project configurations - like Dockerfiles, .env files.

[![License](https://shields.io)](LICENSE)

## ✨ Key features

* **Blazingly fast:** full code written in idiomatic Rust.
* **Support linting for:** .env, Dockerfiles.

## Goals
* **Add support for other configurations:** docker.compose.yml, CI/CD pipelines.
* **Add support for different output:** JSON, YML.
* **Add documentation**.
---

## 🛠 Installation and building

To build, you will need the **Rust** toolchain (`rustc` and `cargo`) installed.

### Option 1: Quick installation via Cargo
```bash
cargo install --git https://github.com/def1ne0/ucl-rs
```

### Option 2: Manual build from repository
1. Clone the repository and navigate to the project directory:
   ```bash
   git clone https://github.com/def1ne0/ucl-rs
   cd ucl-rs
   ```

2. Build the release version:
   ```bash
   cargo build --release
   ```

3. *(Optional)* Copy the compiled binary file to a system directory that is in your `PATH`:
   ```bash
   sudo cp target/release/ucl-rs /usr/local/bin/
   ```

---

## 🚀 Example usage

### Commands list
```bash
ucl --help
```

### Basic usage
```bash
ucl [OPTIONS] [PATHS]... [COMMAND]
```

**Example command and output:**
```bash
./target/release/ucl /home/define/Documents/asm_labs/lab8/Dockerfile.arm64
```
```text
DOCK006

  ⚠ no USER instruction in the final build stage
   ╭─[/home/define/Documents/asm_labs/lab8/Dockerfile.arm64:1:1]
 1 │ FROM --platform=linux/arm64 debian:trixie
   · ──┬─
   ·   ╰── final stage starts here
 2 │
   ╰────
  help: without USER the container runs as root; create a dedicated user and switch to it before ENTRYPOINT/CMD, e.g. `USER 1000:1000`

DOCK009

  ☞ no HEALTHCHECK instruction
  help: add a HEALTHCHECK (e.g. `HEALTHCHECK CMD curl -f http://localhost/health || exit 1`) so orchestrators can restart unhealthy containers

ucl: found 2 problem(s) in 1 file(s): 0 error(s), 1 warning(s), 1 advice
```
---

## ⚙️ Available args and flags

| Flag / Option | Description                   |
| :--- |:------------------------------|
| `--help` | Display reference information |
| `--version` | Display version               |
| `--fix` | Enable auto-fix               |
| `--skip <RULE1,RULE2,...>` | Skip these rules              |
| `--rules <RULE1,RULE2,...>` | Run a subset of these rules   |

---