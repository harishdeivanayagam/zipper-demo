use zipper::core::*;
use zipper::{page, view};

#[page]
pub fn page(_ctx: PageCtx) -> View {
    view! {
        <div class="mx-auto max-w-2xl space-y-4 p-8">
            <h1 class="text-2xl font-bold text-slate-900">"About zipper"</h1>
            <p class="text-slate-600">
                "zipper is a Rust full-stack framework: pages are SSR and hydrate, "
                "state is reactive, and the view compiler emits vanilla JS."
            </p>
            <a href="/" data-zk-link class="text-sm text-blue-600 underline">"← back to todos"</a>
        </div>
    }
}
