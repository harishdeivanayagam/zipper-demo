use zipper::core::*;
use zipper::view;

#[page]
pub async fn page(ctx: PageCtx) -> View {
    let id: i64 = ctx.param("id").and_then(|s| s.parse().ok()).unwrap_or(0);
    let todo = crate::repo::todo::get(id).await.ok().flatten();
    let text = match &todo {
        Some(t) => format!("#{} — {}", t.id, t.title),
        None => "not found".to_string(),
    };

    view! {
        <div class="mx-auto max-w-xl space-y-4 p-8">
            <h1 class="text-2xl font-bold text-slate-900">"Todo detail"</h1>
            <p class="text-slate-700">{text}</p>
            <a href="/" data-zk-link class="text-sm text-blue-600 underline">"← back"</a>
        </div>
    }
}
