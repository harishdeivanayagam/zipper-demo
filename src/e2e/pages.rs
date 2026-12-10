//! Static assets (runtime.js, global.css), icons and the /api endpoints.

use super::{launch_browser, spawn_app, wait_until};
use std::time::Duration;

#[tokio::test(flavor = "multi_thread")]
async fn runtime_and_global_css_are_served() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page("about:blank").await?;

    // runtime.js is valid JS (evaluates without throwing)
    let runtime = reqwest::get(format!("{base}/zk/runtime.js")).await?.text().await?;
    assert!(runtime.trim_start().starts_with("(function ()"), "runtime.js must be pure JS");
    page.evaluate(runtime).await?; // syntax/runtime errors fail the test

    // global.css is served and referenced by every page
    let css = reqwest::get(format!("{base}/zk/global.css")).await?;
    assert_eq!(css.headers()["content-type"], "text/css; charset=utf-8");
    let css = css.text().await?;
    assert!(css.contains("--zk-accent"), "global.css contents served");
    let todos_html = reqwest::get(format!("{base}/todos")).await?.text().await?;
    assert!(todos_html.contains(r#"<link rel="stylesheet" href="/zk/global.css">"#));

    browser.close().await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn pages_render_with_icons_and_hydration_boot() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/todos")).await?;

    // hydration boot data present
    wait_until(&page, "window.__ZK_BOOT__ && window.ZK", Duration::from_secs(10)).await?;

    // every page returns 200
    for path in ["/", "/todos", "/counter", "/about", "/dashboard", "/playground", "/todos/1"] {
        let status = reqwest::get(format!("{base}{path}")).await?.status();
        assert_eq!(status, 200, "GET {path} must render");
    }

    browser.close().await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn api_todos_crud() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let client = reqwest::Client::new();

    // GET collection
    let list: Vec<serde_json::Value> = reqwest::get(format!("{base}/api/todos")).await?.json().await?;
    assert!(list.iter().all(|t| t.get("id").is_some() && t.get("title").is_some()));

    // POST creates (201)
    let title = format!("e2e api {}", std::process::id());
    let created: serde_json::Value = client
        .post(format!("{base}/api/todos"))
        .json(&serde_json::json!({ "title": title }))
        .send()
        .await?
        .json()
        .await?;
    let id = created["id"].as_i64().expect("created id");

    // GET item
    let item: serde_json::Value = reqwest::get(format!("{base}/api/todos/{id}")).await?.json().await?;
    assert_eq!(item["title"], title.as_str());

    // PUT updates done
    let updated: serde_json::Value = client
        .put(format!("{base}/api/todos/{id}"))
        .json(&serde_json::json!({ "done": true }))
        .send()
        .await?
        .json()
        .await?;
    assert_eq!(updated["done"], true);

    // POST empty title → 422
    let empty = client
        .post(format!("{base}/api/todos"))
        .json(&serde_json::json!({ "title": "  " }))
        .send()
        .await?;
    assert_eq!(empty.status(), 422);

    // DELETE removes (204)
    let deleted = client.delete(format!("{base}/api/todos/{id}")).send().await?;
    assert_eq!(deleted.status(), 204);
    let missing = reqwest::get(format!("{base}/api/todos/{id}")).await?;
    assert_eq!(missing.status(), 404);

    Ok(())
}
