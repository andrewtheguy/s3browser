# S3 Browser

A web-based file manager for AWS S3 and S3-compatible storage services (Backblaze B2, GarageHQ, etc.).

> [!WARNING]
> This is pre-release software (0.1.x). No compatibility between versions is guaranteed while the version remains 0.1.x. It has been used for basic operations with S3, Backblaze B2, and GarageHQ, but it is not extensively tested yet, particularly around error handling.

## Features

- Browse S3 buckets with folder navigation
- Upload files and folders up to 5GB per file with multipart upload and in-session retry/resume support
- Download individual files and folder contents through the authenticated server proxy (no direct S3 URLs exposed to the browser)
- Create folders
- Delete files
- Copy and move files or folders
- Preview common text, PDF, image, video, and audio files
- Auto-detect bucket region or specify manually
- Support for custom S3-compatible endpoints
- Save and manage multiple S3 connection profiles
- Experimental search across indexed object keys and text-file contents (`s3browser index`)

## Vendor Support

Current vendor detection (based on endpoint):

- AWS S3
- Backblaze B2
- Other S3-compatible providers (treated as "other")

Object encryption reporting varies by vendor. If the object metadata does not include encryption fields, the UI shows `None` for AWS S3 and Backblaze B2, and `Unknown` for other vendors to avoid false positives. This list is intended to grow as vendor-specific behavior is documented.

## Install

Each manual release publishes standalone binaries (Linux x86_64/arm64, macOS arm64, with the frontend embedded) and a multi-arch Docker image to GitHub Container Registry.

### Quick install (latest release binary)

Downloads the binary for your platform from GitHub Releases, verifies its SHA-256 digest, and installs it to `~/.local/bin/s3browser`. Requires `curl` or `wget`.

```bash
curl -fsSL https://raw.githubusercontent.com/andrewtheguy/s3browser/main/scripts/install.sh | bash
```

Re-run the command to upgrade. Pass a tag (`... | bash -s -- v0.2.0`) for a specific release, `--prerelease` for the latest prerelease, or `--download-only` to save the binary in the current directory instead.

### From Docker

```bash
docker run -d --name s3browser -p 8170:8170 \
  -v "$HOME/.s3browser:/opt/s3browser/etc:ro" \
  -v "$HOME/.s3browser:/opt/s3browser/var" \
  ghcr.io/andrewtheguy/s3browser:latest
```

The image keeps everything under `/opt/s3browser`:

| Path | Contents |
|------|----------|
| `etc/` | `login.password`, `encryption.key` and the optional `config.toml` (see [Configuration](#configuration)); only read, and not needed when the `S3BROWSER_*` environment variables supply the settings |
| `var/` | The SQLite databases and lock files; mount it so they outlive the container |
| `versions/<version>/` | The release itself: `bin/s3browser` and `share/doc/s3browser/config.toml.example` |
| `current` | Link to that version |

The command above mounts `~/.s3browser`, which holds both kinds of file outside a container, as both directories; two separate directories work as well.

The image runs as a non-root `app` user (UID 1000). If your host UID is not 1000, either run with `--user "$(id -u):$(id -g)"` or `chown -R 1000:1000 ~/.s3browser` so the container can read `etc` and write to `var`.

The entrypoint is the `s3browser` binary and the default command is `server`, so arguments after the image name are s3browser's own, e.g. `server --bind [::]:8170`. To index a connection in the running container:

```bash
docker exec s3browser /opt/s3browser/current/bin/s3browser index --connection 1
```

### From source

Requires a Rust toolchain, [Bun](https://bun.sh/), and on Linux `clang` + `mold` (see `.cargo/config.toml`).

```bash
git clone https://github.com/andrewtheguy/s3browser.git
cd s3browser
cargo install --path . --locked
```

### Run

After installing via any of the non-Docker methods above, start the server with:

```bash
s3browser server
```

The Docker image runs `s3browser server` by default.

## Tech Stack

- **Frontend**: React, TypeScript, Tailwind CSS, Radix UI primitives, lucide-react icons
- **Backend**: Rust — axum, aws-sdk-s3, sqlx (SQLite), RustCrypto (scrypt, AES-256-GCM)
- **Build**: Cargo (a release build embeds the frontend), Vite (frontend bundler), Bun (frontend package manager)

## Getting Started

### Prerequisites

- A Rust toolchain ([rustup](https://rustup.rs/)); on Linux also `clang` and `mold`
- [Bun](https://bun.sh/) 1.0+ on `PATH`: `build.rs` uses it to build the frontend (running a frozen `bun install` first, so dependencies always match `bun.lock`)

### Configuration

Create the configuration directory and set up required credentials:

```bash
mkdir -p ~/.s3browser
chmod 700 ~/.s3browser
```

**Login Password** (required):

The password must be at least 16 characters. Environment variable takes precedence over file. The example command below generates a 44-character password.

```bash
# Option 1: Password file (recommended for persistence)
openssl rand -base64 32 > ~/.s3browser/login.password
chmod 600 ~/.s3browser/login.password

# Option 2: Environment variable (takes precedence if both are set)
export S3BROWSER_LOGIN_PASSWORD="your-password-here"
```

**Encryption Key** (required - encrypts saved S3 credentials at rest):

The encryption key must be at least 32 characters. Environment variable takes precedence over file.

```bash
# Option 1: Key file (recommended for persistence)
openssl rand -base64 32 > ~/.s3browser/encryption.key
chmod 600 ~/.s3browser/encryption.key

# Option 2: Environment variable (takes precedence if both are set)
export S3BROWSER_ENCRYPTION_KEY=$(openssl rand -hex 32)
```

**Optional TOML config** (`~/.s3browser/config.toml`):

Settings other than the encryption key can be put in a TOML file. Environment variables (including a `.env` file in the working directory) take precedence over values defined here. See `config.toml.example` for the template.

```toml
# ~/.s3browser/config.toml
S3BROWSER_BIND = "unix:/tmp/s3browser.sock"
S3BROWSER_LOGIN_PASSWORD = "your-16-plus-char-password"
S3BROWSER_PRESIGNED_URL_TTLS = "1h,1d"
S3BROWSER_SEARCH_WHITELIST_HOSTS = "minio.example.com,objstore.local"
```

The encryption key is intentionally excluded — keep it in `~/.s3browser/encryption.key` or the env var.

### Development

```bash
cargo run -- server --bind 127.0.0.1:8170
```

Open `http://127.0.0.1:8170`. Every build, debug included, compiles the frontend into the binary, so there is no separate dev server; rerun the command after a frontend change and Cargo rebuilds the bundle.

Checks:

```bash
cargo clippy --all-targets -- -D warnings
cargo test
./scripts/e2e.sh                 # real binary against a local Silo S3 server
(cd frontend && bun run lint && bun run typecheck)
```

### Production Build

```bash
cargo build --release
```

As in every build, `build.rs` runs `bun run build` in `frontend/` and embeds the output, so `target/release/s3browser` is a single self-contained binary. Set `S3BROWSER_PREBUILT_FRONTEND=<dir>` to embed an already-built `dist` directory instead of invoking Bun.

The binary is a multi-command CLI:

```bash
s3browser server                          # run the HTTP server
s3browser server -b :8080                 # bind on all interfaces, port 8080
s3browser server --bind 127.0.0.1:3000    # localhost only
s3browser server --bind [::1]:3000        # IPv6 localhost
s3browser server --bind unix:/tmp/s3browser.sock   # bind a Unix domain socket
s3browser index --connection 1            # crawl + index a saved S3 connection
s3browser index --connection 1 --bucket my-bucket --batch-size 500
s3browser index --reset                   # delete the search index DB
s3browser --help                          # top-level help
s3browser --version                       # version info
```

`s3browser server` listens on all interfaces on port `8170` by default. Use `--bind 127.0.0.1:8170` for localhost-only access, or `--bind unix:/tmp/s3browser.sock` to listen on a Unix domain socket (handy behind a reverse proxy such as Caddy). Point the socket at a directory you can write to — `/tmp` and `/run/user/$(id -u)` work without extra setup, whereas a system path like `/run/s3browser.sock` first needs that directory created and owned by the user running the server. Keep socket paths short — the OS caps them at 108 bytes. When `--bind` is omitted, the bind address falls back to the `S3BROWSER_BIND` environment variable (e.g. `S3BROWSER_BIND=:8080` or `S3BROWSER_BIND=unix:/tmp/s3browser.sock`); `S3BROWSER_BIND` can also be set in `config.toml`. Run `s3browser server --help` or `s3browser index --help` for subcommand-specific options.

Log verbosity follows `RUST_LOG` (default `info`).

## Usage

### Login Flow

1. **Sign in** with your password (from `~/.s3browser/login.password` or environment variable)
2. **Enter a profile name and S3 credentials** (Access Key ID, Secret Access Key, endpoint)
3. **Select or enter a bucket** to browse
4. The connection profile is saved or updated when you connect

### Connecting to AWS S3

1. Sign in with your password
2. Enter a profile name, AWS Access Key ID, and Secret Access Key
3. Enter the bucket name (or leave empty to list available buckets)
4. Optionally check "Auto-detect region" or enter the region manually (e.g., `us-east-1`)

### Connecting to S3-Compatible Services

For MinIO, DigitalOcean Spaces, or other S3-compatible services:

1. Sign in with your password
2. Enter a profile name and access credentials
3. Enter the custom endpoint URL (e.g., `http://localhost:9000` for local MinIO)
4. Enter the bucket name
5. Enter the region if required by the service

### Saved Connections

Connections are saved as profiles when you connect:

1. Enter a profile name (1-64 characters; letters, numbers, dots, underscores, and hyphens only)
2. All credentials are saved (secret access key encrypted with AES-256-GCM)
3. Select a saved connection from the dropdown to quickly fill in credentials
4. Existing saved connections keep the stored secret key unless you choose to change it

## Data Storage

Persistent app data is stored in `~/.s3browser/` (in the Docker image, the databases are in `/opt/s3browser/var/` and the other files in `/opt/s3browser/etc/`):

| File | Purpose |
|------|---------|
| `s3browser.db` | SQLite database (saved connections) |
| `s3browser-index.db` | SQLite search index (object keys, metadata, and indexed text contents) |
| `encryption.key` | Encryption key for S3 credentials |
| `login.password` | Login password |
| `config.toml` | Optional TOML config (all settings except encryption key) |

SQLite may also create `*-wal` and `*-shm` files for these databases. The server command uses `s3browser.lock` while running to prevent multiple instances; the indexer uses `s3browser-index.lock`.

## Session Behavior

- Session expires after **4 hours of inactivity**
- Each authenticated request refreshes the session timer
- Active users stay logged in indefinitely
- To invalidate all sessions: change the login password and restart the server

## Limitations

| Action | Limit / behavior |
| --- | --- |
| Browse (list objects) | S3 returns keys and common prefixes in lexicographic order. The UI shows folders first and files second; by default each group is sorted by name, and the file group can also be sorted by size or last-modified time. Sorting is applied only within the current 5,000-item browse window (see examples below). |
| Upload | No item-count cap; constrained by browser file selection, per-file size limits, and concurrency. Max file size 5GB; files >= 10MB use multipart with 10MB parts (single uploads are for files < 10MB). Upload resume state is in memory and only works while the tab/session remains active. |
| Delete | No hard item cap overall in the UI flow; requests are chunked to at most 1,000 objects and about 90KB per request body. Large folder deletes prompt every 10,000 discovered objects while gathering the plan. |
| Copy / Move | No hard item cap overall in the UI flow; requests are chunked to at most 1,000 operations per request. Objects larger than 5GB are copied with multipart copy using 100MB parts. |
| Download | All file downloads and every preview type stream through authenticated server routes. Multi-file downloads are streamed as one ZIP archive, in every browser, without buffering the archive in browser memory. The browser never receives a direct S3 URL through normal browse/preview/download flows. |
| Copy Presigned URL | The "Copy Presigned URL" menu item is the one intentional exception to the proxy-only model: it returns an S3 presigned URL for the user to share. TTL must be between 60 seconds (application-level validation) and 7 days (AWS S3 presigned URL limit), default 1 hour if not provided. |
| Search | Requires an explicit, allowlisted S3 endpoint host and a local index built with `s3browser index`. The index stores object keys, size/last-modified metadata, and up to 2 MiB of text content per indexed text object in `~/.s3browser/s3browser-index.db`. |
| Show Versions | Deleted folder detection (folders where all contents are deleted) only works accurately in the first 5,000-item window. Folders in subsequent windows may appear as live even if all their contents are deleted. |

### Browse window caveats (examples)

- Sorting happens within the current window only. A folder that falls into a later window won’t appear at the top until you switch to the window that includes it.
- Use the in-app “Load previous/next 5,000” controls to switch windows for larger folders.

**Example 1: Folder name pushes it to a later window**
- Suppose a prefix contains 6,000 items.
- The first 5,000 lexicographic keys are mostly files like `a-0001.txt` … `m-4999.txt`.
- A folder named `z-logs/` appears after those keys lexicographically, so it lands in the 5,001–6,000 window.
- In the first window, you won’t see `z-logs/` at the top, even though the UI sorts folders first—because it isn’t in that window yet.
- When you load the next 5,000 window, `z-logs/` will appear at the top of that window.

**Example 2: Mixed folders and files**
- If the first window includes folders `b-1/`, `b-2/` and files `a-1.txt`, `a-2.txt`, the UI will show `b-1/`, `b-2/` first, then `a-1.txt`, `a-2.txt` (folders are grouped before files within the window).
- If folders like `reports/` or `yearly/` fall into the next 5,000-item window, they won’t appear at all on the first window until you load that next window.

## Security

> **Important**: This application is intended for **private network** or **personal/trusted device** use only.

- Single-user authentication with password
- S3 secret access keys encrypted with AES-256-GCM at rest
- Encryption key required via environment variable or key file
- HTTP-only cookies with sliding 4-hour expiration
- Path traversal protection on all file operations
- Configuration files should be secured with 0600 permissions

**Data transmission**:
- Saved S3 secret keys are not returned to the client during normal browsing or connection selection
- Secret keys are only sent from client to server when creating a new connection or changing an existing key
- When using a saved connection, the secret key does not need to be re-entered (stored securely on server)
- To change a saved connection's secret key, enter a new value in the form
- Exporting an AWS or rclone profile intentionally decrypts the saved secret key server-side and sends it to the browser as a downloaded config file; only do this on trusted devices
- List, upload, delete, copy, move, metadata, and bucket-info operations are performed server-side
- All object access from the browser — single and batch downloads, plus text, image, video, audio, and PDF previews — flows through authenticated `/api/download/:connectionId/:bucket/...` routes. Batch downloads are assembled and streamed as a ZIP by the server, so the browser never receives a direct S3 URL through normal browse/preview/download flows.
- The only intentional exception is the explicit "Copy Presigned URL" menu item, which returns a presigned URL for the user to share. Routing everything else through one proxy keeps every S3 request behind the same authentication, removes the need for any CORS configuration on the bucket, and prevents inconsistency where some UI affordances would expose S3 directly while others do not.

**Not recommended for**:
- Public internet deployment
- Multi-tenant environments
- Untrusted networks

## License

MIT
