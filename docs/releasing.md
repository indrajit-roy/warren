# Releases & Download Site

Warren is distributed through [warren.naru.fyi](https://warren.naru.fyi), served by a Svelte frontend and Cloudflare Worker in `apps/web/` backed by the `warren-releases` R2 bucket.

## Download Site Endpoints

| Path | Description |
| :--- | :--- |
| `/` | Landing page in browsers; returns `apps/web/public/install.sh` when requested by `curl` or `wget`. |
| `/latest.json` | Latest version metadata per platform (size, SHA-256, open-source notices). |
| `/download/mac`, `/download/linux`, `/download/linux-deb`, `/download/linux-rpm` | Redirects to the latest `.zip`, `.deb`, or `.rpm`. Append `.sha256` for the checksum. |
| `/releases/<version>/...` | Immutable versioned release artifacts. |
| `/sources/...` | Bundled OpenVPN and LZO source tarballs and license texts (GPLv2 compliance). |

### How the Installer Works

- **macOS:** Downloads via `curl` (avoiding the browser quarantine attribute so the currently unsigned `.app` opens without extra prompts), verifies the checksum, stops any running instance, installs to `/Applications`, and launches Warren.
- **Linux:** Detects the distribution and installs the `.deb` via `apt` (Ubuntu 24.04+, Debian 13), `.rpm` via `dnf` (Fedora 43+), or `.rpm` via `rpm-ostree` (Silverblue, Bazzite). Verifies `systemd-resolved` is active before installing. Also supports `wget -qO- https://warren.naru.fyi | sh`.

## Automated Releases (CI)

Merging [Conventional Commits](https://www.conventionalcommits.org/) (`fix:`, `feat:`, `feat!:`) into `main` triggers [`.github/workflows/release.yml`](../.github/workflows/release.yml):

1. **Release Please** opens or updates a release PR that bumps the version in `apps/desktop/src-tauri/tauri.conf.json` and `apps/desktop/src-tauri/Cargo.toml` and updates `CHANGELOG.md`.
2. Merging that release PR tags the release, creates a GitHub Release, builds the macOS (`macos-latest`) and Linux (`ubuntu-24.04`) packages in parallel, publishes them + `latest.json` to Cloudflare R2 (`warren-releases`), deploys `warren.naru.fyi`, and attaches the packages to the GitHub Release.
3. To re-run a build/publish manually for the current version on `main`, trigger the **Release** workflow via `workflow_dispatch` with `force_publish: true`.

Required GitHub repository configuration:
- **Actions secrets:** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
- **Actions → General → Workflow permissions:** enable *Allow GitHub Actions to create and approve pull requests*.

## Manual Release Checklist

1. **Bump the version** in `apps/desktop/src-tauri/tauri.conf.json` and `apps/desktop/src-tauri/Cargo.toml`.
2. **Package macOS** (on an Apple Silicon Mac):
   ```sh
   vp run app:package
   ```
   Produces `dist/Warren-<version>-mac-arm64.zip`.
3. **Package Linux** (on macOS via Apple's `container` tool, or Docker/Podman on Linux):
   ```sh
   vp run app:package:linux
   ```
   Builds `dist/Warren-<version>-linux-amd64.deb` and `dist/Warren-<version>-linux-x86_64.rpm` inside an Ubuntu 24.04 container.
4. **Verify Linux packages & tunnels:**
   ```sh
   bash scripts/check_install_linux.sh --tunnel
   ```
   Tests clean installs on Ubuntu, Debian, and Fedora containers and brings up real tunnels against a test VPN server. *(The first run builds a test kernel with `tun`, taking ~10 minutes. Pass `--live` to verify against the published site instead of local `dist/`.)*
5. **Publish to `warren.naru.fyi`:**
   ```sh
   vp run app:publish
   ```
   Uploads `dist/` to R2, updates `latest.json`, deploys the Worker/site, and prints the release announcement message. Requires `CLOUDFLARE_API_TOKEN` or an active Wrangler session (`pnpm --filter @warren/web exec wrangler login`).

## Build & Compliance Notes

- **Path sanitization:** `scripts/build.sh` remaps the builder's home directory in Rust source paths to `~` so release binaries never leak local usernames. `scripts/package.sh` fails if any unremapped path remains.
- **Bundled OpenVPN (macOS):** The macOS app bundles a custom OpenVPN build linked with OpenSSL, LZO, and LZ4. `scripts/openvpn_notices.sh` (invoked by `build_openvpn.sh`) generates `vendor/openvpn/LICENSES.txt` for inclusion in the app and prepares the source archives uploaded by `publish.sh`.
- **Local site preview:** Run `vp run web:dev` for the Svelte page alone, or `pnpm --filter @warren/web run preview` to run the page and Worker against a local R2 copy.
