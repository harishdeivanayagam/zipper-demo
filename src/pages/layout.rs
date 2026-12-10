use zipper::core::*;
use zipper::{layout, view};

#[layout]
pub fn layout(_ctx: PageCtx, children: Children) -> View {
    view! {
        <div class="min-h-screen bg-slate-50">
            <nav class="border-b border-slate-200 bg-white px-6 py-3 flex items-center gap-6">
                <a href="/" data-zk-link class="text-base font-bold text-slate-900">"zipper"</a>
                <a href="/" data-zk-link class="text-sm text-slate-600 hover:text-slate-900">"Todos"</a>
                <a href="/dashboard" data-zk-link class="text-sm text-slate-600 hover:text-slate-900">"Dashboard"</a>
                <a href="/counter" data-zk-link class="text-sm text-slate-600 hover:text-slate-900">"Counter"</a>
                <a href="/ui" data-zk-link class="text-sm text-slate-600 hover:text-slate-900">"UI Kit"</a>
                <a href="/playground" data-zk-link class="text-sm text-slate-600 hover:text-slate-900">"Playground"</a>
                <a href="/about" data-zk-link class="text-sm text-slate-600 hover:text-slate-900">"About"</a>
                <button type="button" data-zk-lib="theme" data-theme="light" title="Toggle theme"
                    class="zk-theme-btn zk-icon-btn ml-auto border border-slate-200">
                    <span class="zk-icon-sun inline-flex"><zipper::ui::icons::pi::PiSun /></span>
                    <span class="zk-icon-moon inline-flex"><zipper::ui::icons::pi::PiMoon /></span>
                </button>
            </nav>
            {children()}
        </div>
    }
}
