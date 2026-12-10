use zipper::core::*;
use zipper::page;

#[page]
pub fn page(_ctx: PageCtx) -> View {
    zipper::ui::playground::playground()
}
