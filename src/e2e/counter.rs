//! Counter page: reactive signals, event buttons, two-way binding, client nav.

use super::{click, launch_browser, spawn_app, wait_until};
use std::time::Duration;

#[tokio::test(flavor = "multi_thread")]
async fn counter_buttons_update_reactive_text() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/counter")).await?;

    wait_until(&page, "document.querySelector('[data-zk]')", Duration::from_secs(10)).await?;

    // hydrate() must bind the +1 / x2 / reset buttons
    click(&page, "document.querySelectorAll('button')[0]").await?;
    click(&page, "document.querySelectorAll('button')[0]").await?;
    click(&page, "document.querySelectorAll('button')[0]").await?;
    wait_until(&page, "document.body.textContent.includes('3')", Duration::from_secs(5)).await?;

    click(&page, "document.querySelectorAll('button')[1]").await?; // x2
    wait_until(&page, "document.body.textContent.includes('6')", Duration::from_secs(5)).await?;

    click(&page, "document.querySelectorAll('button')[2]").await?; // reset
    wait_until(
        &page,
        "[...document.querySelectorAll('span')].some(s => s.textContent.trim() === '0')",
        Duration::from_secs(5),
    )
    .await?;

    browser.close().await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn counter_two_way_binding() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/counter")).await?;

    wait_until(&page, "document.querySelector('input')", Duration::from_secs(10)).await?;

    // simulate typing: set value + input event → bound text must update
    page.evaluate(
        r#"
        const el = document.querySelector('input');
        el.value = 'hello e2e';
        el.dispatchEvent(new Event('input', { bubbles: true }));
    "#,
    )
    .await?;

    wait_until(
        &page,
        "document.body.textContent.includes('You typed: hello e2e')",
        Duration::from_secs(5),
    )
    .await?;

    browser.close().await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn client_side_navigation() -> anyhow::Result<()> {
    let base = spawn_app().await;
    let mut browser = launch_browser().await?;
    let page = browser.new_page(format!("{base}/counter")).await?;

    wait_until(&page, "document.body.textContent.includes('Counter')", Duration::from_secs(10)).await?;

    // click the data-zk-link to /about — client-side nav swaps the DOM
    page.evaluate(
        r#"document.querySelector('a[href="/about"]').click()"#,
    )
    .await?;

    wait_until(&page, "document.body.textContent.includes('About')", Duration::from_secs(5)).await?;
    wait_until(&page, "location.pathname === '/about'", Duration::from_secs(5)).await?;

    browser.close().await?;
    Ok(())
}
