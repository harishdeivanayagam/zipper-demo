use crate::repo::todo::Todo;
use zipper::core::*;
use zipper::page;

/// /sitemap.xml — returns a raw XML sitemap (served as application/xml,
/// no HTML shell, no layout).
#[page]
pub async fn page(_ctx: PageCtx) -> View {
    let base = "https://example.com";
    let mut urls: Vec<String> = vec![
        "/".to_string(),
        "/todos".to_string(),
        "/dashboard".to_string(),
        "/counter".to_string(),
        "/ui".to_string(),
        "/about".to_string(),
        "/playground".to_string(),
    ];
    // dynamic todo detail routes
    let todos: Vec<Todo> = crate::repo::todo::list().await.unwrap_or_default();
    for t in &todos {
        urls.push(format!("/todos/{}", t.id));
    }

    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for u in &urls {
        xml.push_str(&format!("  <url><loc>{base}{u}</loc></url>\n"));
    }
    xml.push_str("</urlset>");

    View::new(vec![Node::raw(xml)])
}
