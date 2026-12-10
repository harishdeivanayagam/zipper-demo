//! Todos pages: SSR rows, server actions (toggle/delete), TanStack-style
//! query status, refetch, and the add form on the home page.

use super::{click, launch_browser, spawn_app, wait_until};
use std::time::Duration;

/// JS expression resolving to the innermost todo row div containing `title`.
fn row_expr(title: &str) -> String {
    let t = serde_json::to_string(title).unwrap();
    format!(
        r#"(() => {{
            const rows = [...document.querySelectorAll('div')].filter(d =>
                d.querySelector('button[data-zk-action]') && d.textContent.includes({t}));
            return rows[rows.length - 1];
        }})()"#
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn todos_page_renders_rows_icons_and_query() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/todos")).await?;

    // SSR rows render
    wait_until(&page, "document.querySelector('button[data-zk-action]')", Duration::from_secs(10)).await?;

    // icons render as inline svg
    wait_until(&page, "document.querySelectorAll('svg.zk-icon').length > 0", Duration::from_secs(5)).await?;

    // global.css is linked
    wait_until(&page, r#"document.querySelector('link[href="/zk/global.css"]')"#, Duration::from_secs(5)).await?;

    // TanStack-style query resolves after hydration
    wait_until(
        &page,
        "document.querySelector('[data-testid=query-status]').textContent.includes('query: ok')",
        Duration::from_secs(10),
    )
    .await?;

    browser.close().await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn todos_query_refetch_button() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/todos")).await?;

    wait_until(
        &page,
        "document.querySelector('[data-testid=query-status]').textContent.includes('query: ok')",
        Duration::from_secs(10),
    )
    .await?;

    // refetch drops the cache and re-resolves without error
    click(&page, "document.querySelector('[data-testid=refetch]')").await?;
    wait_until(
        &page,
        "document.querySelector('[data-testid=query-status]').textContent.includes('query: ok')",
        Duration::from_secs(10),
    )
    .await?;

    browser.close().await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn todos_toggle_and_delete_via_actions() -> anyhow::Result<()> {
    let base = spawn_app().await;

    // seed a unique todo through the public API
    let client = reqwest::Client::new();
    let title = format!("e2e toggle {}", std::process::id());
    let created: serde_json::Value = client
        .post(format!("{base}/api/todos"))
        .json(&serde_json::json!({ "title": title }))
        .send()
        .await?
        .json()
        .await?;
    let id = created["id"].as_i64().expect("created todo id");
    let row = row_expr(&title);

    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/todos")).await?;
    wait_until(&page, &format!("{row} !== undefined"), Duration::from_secs(10)).await?;

    // toggle via the row's first action button (server action + page reload)
    click(&page, &format!("{row}.querySelector('button[data-zk-action]')")).await?;
    wait_until(
        &page,
        &format!(
            r#"(row => row && row.querySelector('span.uppercase').textContent.trim() === 'done')({})"#,
            row_expr(&title)
        ),
        Duration::from_secs(10),
    )
    .await?;

    // delete via the row's delete action button
    click(
        &page,
        &format!(
            r#"(row => [...row.querySelectorAll('button[data-zk-action]')].find(b => b.getAttribute('data-zk-action').includes('delete_todo')))({})"#,
            row_expr(&title)
        ),
    )
    .await?;
    let gone = format!("!document.body.textContent.includes({})", serde_json::to_string(&title)?);
    wait_until(&page, &gone, Duration::from_secs(10)).await?;

    browser.close().await?;
    let _ = client.delete(format!("{base}/api/todos/{id}")).send().await;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn home_page_add_form_creates_todo() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/")).await?;

    wait_until(&page, "document.querySelector('form[data-zk-action-form]')", Duration::from_secs(10)).await?;

    let title = format!("e2e add {}", std::process::id());
    let t = serde_json::to_string(&title)?;
    page.evaluate(format!(
        r#"
        const input = document.querySelector('form[data-zk-action-form] input[name=title]');
        input.value = {t};
        input.dispatchEvent(new Event('input', {{ bubbles: true }}));
        document.querySelector('form[data-zk-action-form]').requestSubmit();
    "#
    ))
    .await?;

    wait_until(&page, &format!("document.body.textContent.includes({t})"), Duration::from_secs(10)).await?;

    // cleanup: remove the created todo
    let client = reqwest::Client::new();
    let list: Vec<serde_json::Value> = reqwest::get(format!("{base}/api/todos")).await?.json().await?;
    if let Some(todo) = list.iter().find(|t| t["title"].as_str() == Some(&title)) {
        client
            .delete(format!("{base}/api/todos/{}", todo["id"].as_i64().unwrap()))
            .send()
            .await?;
    }

    browser.close().await?;
    Ok(())
}
