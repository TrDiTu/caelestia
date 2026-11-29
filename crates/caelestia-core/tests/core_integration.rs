//! Headless integration tests for `caelestia-core` security & service invariants.

use std::error::Error;
use std::os::unix::fs::PermissionsExt;

use caelestia_core::appdb::{AppDb, parse_exec_argv};
use caelestia_core::dbus::{NotifData, NotificationStore};
use caelestia_core::image_cache::{FillMode, ImageAnalyser, ImageCache};
use caelestia_core::ipc::{IpcClient, IpcRequest, IpcResponse, IpcServer, MAX_IPC_FRAME_BYTES};
use caelestia_core::ocr::OcrEngine;
use caelestia_core::quickshare::{
    Ukey2Session, endpoint_info, resolve_safe_receive_path, sanitize_receive_filename,
};
use caelestia_core::telemetry::TelemetrySampler;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use tokio::io::AsyncWriteExt;
use tokio::net::UnixStream;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn appdb_parses_exec_without_shell_and_scans_temp_desktop_dir() -> TestResult {
    let argv = parse_exec_argv("\"/usr/bin/my app\" --flag %U --name=\"x\"");
    assert_eq!(argv, vec!["/usr/bin/my app", "--flag", "--name=x"]);

    let tmp = tempfile::tempdir()?;
    let apps = tmp.path().join("applications");
    std::fs::create_dir_all(&apps)?;
    std::fs::write(
        apps.join("demo.desktop"),
        "[Desktop Entry]\nType=Application\nName=DemoApp\nExec=/usr/bin/demo --arg\n",
    )?;

    let mut db = AppDb::new();
    let count = db.scan_dirs(&[apps])?;
    assert_eq!(count, 1);
    assert_eq!(db.ranked(&[]).len(), 1);
    Ok(())
}

#[test]
fn image_cache_and_analyser_roundtrip_and_reject_oversized_bounds() -> TestResult {
    let tmp = tempfile::tempdir()?;
    let src = tmp.path().join("wall.png");
    let mut img = RgbaImage::new(32, 32);
    for px in img.pixels_mut() {
        *px = Rgba([200, 100, 50, 255]);
    }
    DynamicImage::ImageRgba8(img).save_with_format(&src, ImageFormat::Png)?;

    let cache_dir = tmp.path().join("cache");
    let dst = ImageCache::cache_path_for(&cache_dir, &src, 16, 16, FillMode::Crop);
    ImageCache::ensure_cached(&src, &dst, 16, 16, FillMode::Crop)?;
    assert!(dst.exists());

    let analysis = ImageAnalyser::analyse_path(&src, 16)?;
    assert_eq!(analysis.dominant_rgb, [200, 100, 50]);

    // Decompression-bomb guard: >16384px target dimension must be rejected.
    let bad_dst = ImageCache::cache_path_for(&cache_dir, &src, 20_000, 20_000, FillMode::Fit);
    assert!(ImageCache::ensure_cached(&src, &bad_dst, 20_000, 20_000, FillMode::Fit).is_err());
    Ok(())
}

#[test]
fn quickshare_crypto_and_traversal_guards() -> TestResult {
    let rec = endpoint_info::encode("caelestia-host");
    assert!(endpoint_info::is_visible(&rec));
    let b64 = endpoint_info::to_base64_url(&rec);
    let decoded = endpoint_info::from_base64_url(&b64).ok_or("b64 decode failed")?;
    assert_eq!(
        endpoint_info::decode_device_name(&decoded).as_deref(),
        Some("caelestia-host")
    );

    let init = Ukey2Session::new();
    let resp = Ukey2Session::new();
    let init_pub = init.public_key_sec1().to_vec();
    let resp_pub = resp.public_key_sec1().to_vec();
    let k_init = init.derive_keys(&resp_pub, true)?;
    let k_resp = resp.derive_keys(&init_pub, false)?;
    assert_eq!(k_init.pin_code(), k_resp.pin_code());

    let ct = k_init.encrypt(b"hello-quickshare")?;
    assert_eq!(k_resp.decrypt(&ct)?, b"hello-quickshare");

    for bad in [
        "../evil.txt",
        "/etc/passwd",
        "sub/file.txt",
        "..",
        ".",
        "a\0b",
    ] {
        assert!(sanitize_receive_filename(bad).is_err());
    }
    let tmp = tempfile::tempdir()?;
    let ok_path = resolve_safe_receive_path(tmp.path(), "photo.jpg")?;
    assert!(ok_path.ends_with("photo.jpg"));

    let ocr = OcrEngine::new();
    assert!(!ocr.is_loaded());
    assert!(ocr.recognize_rgba(4, 4, &[0u8; 8]).is_err());
    Ok(())
}

#[tokio::test]
async fn ipc_enforces_0700_dir_0600_socket_and_frame_cap() -> TestResult {
    let tmp = tempfile::tempdir()?;
    std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o755))?;
    let bad_sock = tmp.path().join("bad.sock");
    assert!(IpcServer::bind(&bad_sock).is_err());

    std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o700))?;
    let sock_path = tmp.path().join("caelestia-shell.sock");
    let server = IpcServer::bind(&sock_path)?;
    assert_eq!(
        std::fs::metadata(&sock_path)?.permissions().mode() & 0o777,
        0o600
    );

    let srv_path = sock_path.clone();
    let handle = tokio::spawn(async move {
        let first = server
            .serve_one(|req| match req {
                IpcRequest::Ping => IpcResponse::ok(serde_json::json!({ "pong": true })),
                _ => IpcResponse::err("unexpected"),
            })
            .await;
        assert!(first.is_ok());

        let second = server
            .serve_one(|_| IpcResponse::ok(serde_json::json!(true)))
            .await;
        assert!(second.is_err());
    });

    let resp = IpcClient::send(&srv_path, &IpcRequest::Ping).await?;
    assert!(resp.ok);

    let mut raw = UnixStream::connect(&srv_path).await?;
    let oversized = vec![b'a'; MAX_IPC_FRAME_BYTES + 128];
    let _ = raw.write_all(&oversized).await;
    drop(raw);
    handle.await?;
    Ok(())
}

#[test]
fn telemetry_and_notification_store_work_headlessly() {
    let mut sampler = TelemetrySampler::new();
    let snap = sampler.sample();
    assert!(snap.mem_total_bytes > 0);

    let mut store = NotificationStore::new(2);
    let make_notif = |summary: &str| NotifData {
        id: 0,
        app_name: "app".into(),
        app_icon: String::new(),
        summary: summary.into(),
        body: "body".into(),
        urgency: 1,
        transient: false,
        actions: Vec::new(),
    };
    store.push(0, make_notif("s1"));
    store.push(0, make_notif("s2"));
    store.push(0, make_notif("s3"));
    assert_eq!(store.len(), 2);
}
