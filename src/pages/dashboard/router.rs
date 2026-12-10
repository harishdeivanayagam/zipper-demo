use crate::repo::todo::Todo;
use zipper::core::{AttrValue, Node, PageCtx, View};
use zipper::ui::chart::{bar_chart, doughnut_chart};
use zipper::ui::data_grid::{data_grid, Column};
use zipper::{page, view};

#[page]
pub async fn page(_ctx: PageCtx) -> View {
    // normal Rust fetch: call the repo directly, no HTTP hop
    let todos: Vec<Todo> = crate::repo::todo::list().await.unwrap_or_default();

    let rows: Vec<serde_json::Value> = todos
        .iter()
        .map(|t| {
            serde_json::json!({
                "id": t.id,
                "title": t.title,
                "status": if t.done { "done" } else { "open" },
                "x": "",
            })
        })
        .collect();

    let columns = vec![
        Column::new("id", "ID"),
        Column::new("title", "Title"),
        Column::new("status", "Status"),
        Column::plain("x", "Actions"),
    ];

    let done = todos.iter().filter(|t| t.done).count() as f64;
    let open = todos.len() as f64 - done;
    let per_id: Vec<(String, f64)> = todos.iter().map(|t| (format!("#{0}", t.id), if t.done { 1.0 } else { 0.0 })).collect();

    let grid = data_grid(&columns, &rows);
    let pie = doughnut_chart(&[("done".into(), done), ("open".into(), open)], "Completion", 220);
    let bars = bar_chart(&per_id, "Todos by id", 220);

    View::new(vec![Node::el(
        "div",
        vec![("class".into(), AttrValue::st("mx-auto max-w-4xl space-y-10 p-8"))],
        vec![],
        vec![],
        vec![
            heading("Dashboard"),
            Node::view(section("DataGrid (zipper::ui::DataGrid — TanStack-style: click headers to sort, type to filter)", grid)),
            Node::view(section("Status", pie)),
            Node::view(section("Per-todo", bars)),
            Node::view(view! {
                <a href="/" data-zk-link class="text-sm text-blue-600 underline">"← back to todos"</a>
            }),
        ],
    )])
}

fn heading(text: &str) -> Node {
    Node::el(
        "h1",
        vec![("class".into(), AttrValue::st("text-2xl font-bold text-slate-900"))],
        vec![],
        vec![],
        vec![Node::text(text)],
    )
}

fn section(title: &str, body: View) -> View {
    View::new(vec![
        Node::el(
            "h2",
            vec![("class".into(), AttrValue::st("text-sm font-semibold text-slate-500"))],
            vec![],
            vec![],
            vec![Node::text(title)],
        ),
        Node::view(body),
    ])
}

