//! E2E automation tests driven by chromiumoxide (Chrome DevTools Protocol).
//!
//! Each test boots the real app on a random port and drives a headless
//! Chrome against it: clicking buttons, typing, navigating and asserting
//! on the live DOM — like Playwright/Cypress, but in Rust.
//!
//! Run with: `cargo test -p example-app`
//! Chrome must be installed (or point `CHROME_PATH` at the binary).

use crate::app;
use chromiumoxide::{Browser, BrowserConfig};
use futures::StreamExt;
use std::time::Duration;

mod counter;
mod pages;
mod todos;

/// Chrome executable detection: env override first, then standard locations.
fn chrome_path() -> anyhow::Result<std::path::PathBuf> {
    if let Ok(p) = std::env::var("CHROME_PATH") {
        return Ok(std::path::PathBuf::from(p));
    }
    for p in [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
    ] {
        let path = std::path::PathBuf::from(p);
        if path.exists() {
            return Ok(path);
        }
    }
    anyhow::bail!("no Chrome/Chromium found — install Chrome or set CHROME_PATH")
}

/// Boots the app on a free port; returns the base URL.
async fn spawn_app() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let app = app().await.unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://127.0.0.1:{port}")
}

/// Launches a headless Chrome with a unique profile dir (tests run in
/// parallel — a shared profile would hit Chrome's SingletonLock).
async fn launch_browser() -> anyhow::Result<Browser> {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let profile = std::env::temp_dir().join(format!(
        "zk-e2e-{}-{}",
        std::process::id(),
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let config = BrowserConfig::builder()
        .chrome_executable(chrome_path()?)
        .user_data_dir(profile)
        .arg("--headless=new")
        .arg("--no-first-run")
        .arg("--disable-gpu")
        .window_size(1280, 900)
        .build()
        .map_err(|e| anyhow::anyhow!("browser config: {e}"))?;
    let (browser, mut handler) = Browser::launch(config).await?;
    tokio::spawn(async move {
        while let Some(event) = handler.next().await {
            if let Err(e) = event {
                eprintln!("zk-e2e handler error: {e}");
                break;
            }
        }
        eprintln!("zk-e2e handler stream ended");
    });
    Ok(browser)
}

/// Polls a JS expression (must return a bool/truthy value) until true.
async fn wait_until(page: &chromiumoxide::Page, expr: &str, timeout: Duration) -> anyhow::Result<()> {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let ok = page.evaluate(format!("!!({expr})")).await;
        let truthy = match ok {
            Ok(r) => matches!(r.into_value::<bool>(), Ok(true)),
            Err(_) => false,
        };
        if truthy {
            return Ok(());
        }
        if tokio::time::Instant::now() > deadline {
            anyhow::bail!("timeout waiting for: {expr}");
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Clicks the element produced by a JS expression (synthetic DOM click,
/// bubbles to zipper's delegated listeners).
async fn click(page: &chromiumoxide::Page, js_element_expr: &str) -> anyhow::Result<()> {
    page.evaluate(format!("{js_element_expr}.click()")).await?;
    Ok(())
}
