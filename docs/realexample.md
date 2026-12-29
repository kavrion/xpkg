# Real Example — End-to-End xfetch Packaging with xpkg for xpm

This document records a real, reproducible packaging run for `xfetch` using `xpkg`, plus synchronization validation from `xpm` against local `file://` repositories.

Execution date: 2026-03-17

Path conventions for this document:

- sibling checkouts are referenced relative to the workspace directory that holds `xfetch/`, `xpkg/`, `xpm/` and `x-repo/`;
- `/srv/xpkg-example` is a generic scratch location for build outputs, temporary repositories and test configuration files.

## Goals

1. Create an `XBUILD` recipe for `xfetch`.
2. Build a real `.xp` package with `xpkg`.
3. Validate the artifact with `xpkg info` and `xpkg lint`.
4. Publish it to static repository layouts.
5. Verify that `xpm sync` downloads and parses the `.db`.
6. Reproduce the same flow directly inside `x-repo` layout.

## Repository URLs

The project owner moved from the personal `xscriptor` account to the
`equislinux` organization and later to the `kavrion` organization.

- Current project repositories: `https://github.com/kavrion/xpkg`,
  `https://github.com/kavrion/xpm` and `https://github.com/kavrion/xpm-aur`.
- Historical `x-repo` repository URL at the time of the run: `https://github.com/equislinux/x-repo`
- GitHub Pages endpoint still used in tooling: `https://equislinux.github.io/x-repo`

## Repositories Used

- `xfetch/`
- `xpkg/`
- `xpm/`
- `x-repo/`

`xfetch` snapshot used:

- short commit: `41ad407`
- total commits: `31`

## Recipe File Created

File:

- `xfetch/packaging/xpkg/XBUILD`

Recipe content:

```toml
[package]
name = "xfetch"
version = "0.1.0"
release = 1
description = "Cross-platform system information fetch tool written in Rust"
url = "https://github.com/xfetch-cli/xfetch"
license = ["MIT"]
arch = ["x86_64"]

[dependencies]
depends = ["glibc"]
makedepends = ["cargo", "gcc", "rust"]

[source]
urls = []

[build]
prepare = """
REPO_ROOT=\"$(cd \"$startdir/../..\" && pwd)\"
rm -rf \"$SRCDIR/xfetch-src\"
mkdir -p \"$SRCDIR/xfetch-src\"
cp -a \"$REPO_ROOT/.\" \"$SRCDIR/xfetch-src/\"
rm -rf \"$SRCDIR/xfetch-src/target\"
"""

build = """
cd \"$SRCDIR/xfetch-src\"
cargo build --release --locked
"""

package = """
cd \"$SRCDIR/xfetch-src\"
install -Dm755 \"target/release/xfetch\" \"$PKGDIR/usr/bin/xfetch\"
install -Dm644 LICENSE \"$PKGDIR/usr/share/licenses/xfetch/LICENSE\"
install -Dm644 README.md \"$PKGDIR/usr/share/doc/xfetch/README.md\"
cp -a configs \"$PKGDIR/usr/share/xfetch/\"
cp -a logos \"$PKGDIR/usr/share/xfetch/\"
"""
```

## Full Reproduction Run (Fresh)

### 1. Build package

From the workspace root:

```bash
cd xpkg
cargo run -p xpkg -- build \
  -f ../xfetch/packaging/xpkg/XBUILD \
  --builddir /srv/xpkg-example/build \
  --outdir /srv/xpkg-example/out \
  --no-check -vv
```

Main result:

- Build succeeded.
- Binary stripping applied (`Stripped 1 ELF binaries`).
- Artifact generated:
  - `/srv/xpkg-example/out/xfetch-0.1.0-1-x86_64.xp`
  - reported size: `1302.1 KiB`

### 2. Inspect package metadata

```bash
cd xpkg
cargo run -p xpkg -- info /srv/xpkg-example/out/xfetch-0.1.0-1-x86_64.xp --files
```

Key output:

- `Name: xfetch`
- `Architecture: x86_64`
- `Depends On: glibc`
- `Files: 47`
- Includes:
  - `usr/bin/xfetch`
  - `usr/share/licenses/xfetch/LICENSE`
  - `usr/share/doc/xfetch/README.md`
  - assets under `usr/share/xfetch/` (`configs`, `logos`)

### 3. Lint package

```bash
cd xpkg
cargo run -p xpkg -- lint /srv/xpkg-example/out/xfetch-0.1.0-1-x86_64.xp
```

Result:

- `0 error(s), 0 warning(s), 4 info(s)`
- Info lines for expected ELF dependencies (`libc`, `libm`, `libgcc_s`, `ld-linux-x86-64.so.2`)

### 4. Compute checksum

```bash
cd /srv/xpkg-example/out
sha256sum xfetch-0.1.0-1-x86_64.xp
```

Checksum:

- `15a4091ae2c61750c0c2201116fd128eb6197ab580bb7ad03f55e901a389bec0`

## Local Static Repo Test (xlocal)

### 1. Create repository database

```bash
mkdir -p /srv/xpkg-example/repo/xlocal/os/x86_64
cd xpkg
cargo run -p xpkg -- repo-add \
  /srv/xpkg-example/repo/xlocal/os/x86_64/xlocal.db.tar.gz \
  /srv/xpkg-example/out/xfetch-0.1.0-1-x86_64.xp
```

### 2. Expose pacman-style filename for xpm sync

```bash
cp /srv/xpkg-example/repo/xlocal/os/x86_64/xlocal.db.tar.gz /srv/xpkg-example/repo/xlocal/os/x86_64/xlocal.db
cp /srv/xpkg-example/out/xfetch-0.1.0-1-x86_64.xp /srv/xpkg-example/repo/xlocal/os/x86_64/
```

### 3. Sync with xpm

Config file used:

- `/srv/xpkg-example/xlocal.conf`

```toml
[options]
root_dir = "/"
db_path = "/srv/xpkg-example/xpm-db"
cache_dir = "/srv/xpkg-example/xpm-cache"
log_file = "/srv/xpkg-example/xpm.log"
gpg_dir = "/srv/xpkg-example/xpm-gpg"
sig_level = "optional"
parallel_downloads = 2
color = true
check_space = false
architecture = "x86_64"

[[repo]]
name = "xlocal"
server = ["file:///srv/xpkg-example/repo/$repo/os/$arch"]
```

Run:

```bash
cd xpm
cargo run -p xpm -- --config /srv/xpkg-example/xlocal.conf sync
```

Result:

- Mirror expansion succeeded.
- `xlocal.db` downloaded and parsed.
- `1 package(s) loaded`.
- `xlocal.files` missing in this test (expected warning, non-blocking).

## Integration Test with x-repo Layout

This reproduces the same flow directly in the `x-repo` publish directory used for Pages.

### 1. Add package to x-repo database

```bash
cd xpkg
mkdir -p ../x-repo/public/repo/x86_64
cargo run -p xpkg -- repo-add \
  ../x-repo/public/repo/x86_64/x.db.tar.gz \
  /srv/xpkg-example/out/xfetch-0.1.0-1-x86_64.xp
```

### 2. Prepare static files expected by xpm sync

```bash
cd xpkg
cp ../x-repo/public/repo/x86_64/x.db.tar.gz \
   ../x-repo/public/repo/x86_64/x.db
```

The `.xp` artifact is intentionally **not** copied into `x-repo`.
For this run, it is hosted in `xfetch` Releases:

- `https://github.com/xfetch-cli/xfetch/releases/download/xfetch-0.1.0-1/xfetch-0.1.0-1-x86_64.xp`

### 3. Validate with xpm

Config file used:

- `/srv/xpkg-example/xrepo.conf`

Point the server below at the absolute path of the local `x-repo/public/repo` checkout.

```toml
[options]
root_dir = "/"
db_path = "/srv/xpkg-example/xpm-db-xrepo"
cache_dir = "/srv/xpkg-example/xpm-cache-xrepo"
log_file = "/srv/xpkg-example/xpm-xrepo.log"
gpg_dir = "/srv/xpkg-example/xpm-gpg"
sig_level = "optional"
parallel_downloads = 2
color = true
check_space = false
architecture = "x86_64"

[[repo]]
name = "x"
server = ["file:///srv/x-repo/public/repo/$arch"]
```

Run:

```bash
cd xpm
cargo run -p xpm -- --config /srv/xpkg-example/xrepo.conf sync
```

Result:

- Mirror resolved to local `x-repo/public/repo/x86_64`.
- `x.db` downloaded and parsed.
- `1 package(s) loaded`.
- `x.files` missing in this test (expected warning, non-blocking).

## Files/Directories Created

Persistent repository files:

- `xfetch/packaging/xpkg/XBUILD`
- `xpkg/docs/realexample.md`
- `x-repo/public/repo/x86_64/x.db.tar.gz`
- `x-repo/public/repo/x86_64/x.db`

Temporary execution files:

- `/srv/xpkg-example/build/`
- `/srv/xpkg-example/out/`
- `/srv/xpkg-example/repo/`
- `/srv/xpkg-example/xpm-db/`
- `/srv/xpkg-example/xpm-cache/`
- `/srv/xpkg-example/xlocal.conf`
- `/srv/xpkg-example/xpm-db-xrepo/`
- `/srv/xpkg-example/xpm-cache-xrepo/`
- `/srv/xpkg-example/xrepo.conf`

## Notes

- This validates packaging and repository metadata generation with `xpkg`.
- This also validates `xpm sync` against static `file://` repo layouts, including `x-repo`.
- Current `xpm` supports dependency resolution, package download, signature/checksum verification, install, upgrade, remove, rollback and diff, including installations from repositories carrying `.xp` artifacts and package URLs hosted externally (for example GitHub Releases).
- The original run exercised `xpm sync`; full install/remove transaction coverage lives in the xpkg↔xpm lifecycle suite (`tests/e2e_xpm_lifecycle.rs`) and xpm's CLI journey tests.
- Any remaining `xscriptor` references in this historical run are provenance only; current project repositories live under the `kavrion` organization and the published Pages endpoint remains under `equislinux.github.io/x-repo`.
