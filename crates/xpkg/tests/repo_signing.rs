//! Signed repository generation: `repo-add --sign` signs the database, files
//! database, history index and removes stale signatures when the key is gone.

use std::fs;
use std::process::{Command, Output};

use sequoia_openpgp::cert::CertBuilder;
use sequoia_openpgp::serialize::Serialize;

fn generate_keys(dir: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let (cert, _) = CertBuilder::general_purpose(None, Some("Repo Signer <signer@example.com>"))
        .generate()
        .expect("generate key");
    let secret_path = dir.join("signing.key");
    let public_path = dir.join("signing.pub");
    let mut secret_file = fs::File::create(&secret_path).expect("create secret key file");
    cert.as_tsk()
        .serialize(&mut secret_file)
        .expect("write secret key");
    let public = cert.strip_secret_key_material();
    let mut public_file = fs::File::create(&public_path).expect("create public key file");
    public
        .serialize(&mut public_file)
        .expect("write public key");
    (secret_path, public_path)
}

fn run(config: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xpkg"))
        .arg("--config")
        .arg(config)
        .args(args)
        .output()
        .expect("run xpkg")
}

fn make_package(path: &std::path::Path, name: &str, version: &str) {
    let pkginfo = format!(
        "pkgname = {name}\npkgver = {version}-1\npkgdesc = test\narch = x86_64\nsize = 32\nbuilddate = 1700000000\n"
    );
    let payload = b"#!/bin/sh\nexit 0\n";
    let mut raw = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut raw);
        let mut header = tar::Header::new_gnu();
        header.set_size(pkginfo.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, ".PKGINFO", pkginfo.as_bytes())
            .unwrap();
        let mut header = tar::Header::new_gnu();
        header.set_size(payload.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(&mut header, format!("usr/bin/{name}"), &payload[..])
            .unwrap();
        builder.finish().unwrap();
    }
    let compressed = zstd::encode_all(raw.as_slice(), 3).unwrap();
    fs::write(path, compressed).unwrap();
}

#[test]
fn repo_add_signs_database_files_and_history_and_verify_accepts_them() {
    let tmp = tempfile::tempdir().unwrap();
    let (secret, public) = generate_keys(tmp.path());
    let config = tmp.path().join("xpkg.conf");
    fs::write(
        &config,
        format!(
            "[options]\nsign = false\nsign_key = \"{}\"\n",
            secret.display()
        ),
    )
    .unwrap();

    let db = tmp.path().join("xrepo.db.tar.zst");
    let package = tmp.path().join("hello-1.0-1-x86_64.xp");
    make_package(&package, "hello", "1.0");

    let output = run(
        &config,
        &[
            "repo-add",
            db.to_str().unwrap(),
            package.to_str().unwrap(),
            "--sign",
        ],
    );
    assert!(
        output.status.success(),
        "repo-add failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for suffix in [
        "xrepo.db.tar.zst.sig",
        "xrepo.files.tar.zst.sig",
        "history.json.sig",
    ] {
        let path = tmp.path().join(suffix);
        assert!(path.is_file(), "missing signature {suffix}");
        assert!(fs::metadata(&path).unwrap().len() > 0);
    }

    let verify = run(
        &config,
        &[
            "verify",
            db.to_str().unwrap(),
            "--key",
            public.to_str().unwrap(),
        ],
    );
    assert!(
        verify.status.success(),
        "verify failed: {}",
        String::from_utf8_lossy(&verify.stderr)
    );
    let stdout = String::from_utf8_lossy(&verify.stdout);
    assert!(stdout.contains("Valid signature"), "{stdout}");

    // Tampering with the signed database must be rejected.
    let mut bytes = fs::read(&db).unwrap();
    bytes[0] ^= 0xff;
    fs::write(&db, bytes).unwrap();
    let tampered = run(
        &config,
        &[
            "verify",
            db.to_str().unwrap(),
            "--key",
            public.to_str().unwrap(),
        ],
    );
    assert!(!tampered.status.success(), "tampered database must fail");
}

#[test]
fn repo_remove_updates_and_signs_database() {
    let tmp = tempfile::tempdir().unwrap();
    let (secret, public) = generate_keys(tmp.path());
    let config = tmp.path().join("xpkg.conf");
    fs::write(
        &config,
        format!(
            "[options]\nsign = false\nsign_key = \"{}\"\n",
            secret.display()
        ),
    )
    .unwrap();

    let db = tmp.path().join("xrepo.db.tar.zst");
    let package = tmp.path().join("hello-1.0-1-x86_64.xp");
    make_package(&package, "hello", "1.0");
    let add = run(
        &config,
        &[
            "repo-add",
            db.to_str().unwrap(),
            package.to_str().unwrap(),
            "--sign",
        ],
    );
    assert!(
        add.status.success(),
        "{}",
        String::from_utf8_lossy(&add.stderr)
    );

    let remove = run(
        &config,
        &["repo-remove", db.to_str().unwrap(), "hello", "--sign"],
    );
    assert!(
        remove.status.success(),
        "repo-remove failed: {}",
        String::from_utf8_lossy(&remove.stderr)
    );

    let sig_exists = tmp.path().join("xrepo.db.tar.zst.sig").is_file();
    if !sig_exists {
        // No packages left in the database: the signature is still refreshed
        // when the database file was rewritten.
        panic!("repo-remove must keep the database signed");
    }
    let verify = run(
        &config,
        &[
            "verify",
            db.to_str().unwrap(),
            "--key",
            public.to_str().unwrap(),
        ],
    );
    assert!(
        verify.status.success(),
        "verify after remove failed: {}",
        String::from_utf8_lossy(&verify.stderr)
    );
}
