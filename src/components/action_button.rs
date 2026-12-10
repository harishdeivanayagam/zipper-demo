//! App-level button wrapper — pages use `<ActionButton …/>` (zipper::ui
//! shadcn-style button) inside view! templates. Events and data-*/class/type
//! attributes are forwarded to the root button element by the view compiler.
//! `icon` renders a leading zipper::ui icon: "plus", "check", "trash", "search",
//! "refresh" — or "" for none.

use zipper::core::{AttrValue, Node, View};

fn icon_node(icon: &str) -> Option<Node> {
    match icon {
        "plus" => Some(Node::view(zipper::ui::icons::pi::PiPlus())),
        "check" => Some(Node::view(zipper::ui::icons::pi::PiCheck())),
        "trash" => Some(Node::view(zipper::ui::icons::pi::PiTrash())),
        "search" => Some(Node::view(zipper::ui::icons::pi::PiMagnifyingGlass())),
        "refresh" => Some(Node::view(zipper::ui::icons::pi::PiArrowsClockwise())),
        _ => None,
    }
}

#[allow(non_snake_case)]
#[zipper::component]
pub fn ActionButton(label: String, variant: String, icon: String) -> View {
    let variant = if variant.is_empty() {
        "default".to_string()
    } else {
        variant
    };
    let variant = variant.as_str();
    let mut kids = Vec::new();
    if let Some(i) = icon_node(&icon) {
        kids.push(i);
    }
    if !label.is_empty() {
        kids.push(Node::text(label));
    }
    View::new(vec![Node::el(
        "button",
        vec![
            ("type".into(), AttrValue::st("button")),
            ("class".into(), AttrValue::st(format!("zk-btn zk-btn-{variant}"))),
        ],
        vec![], vec![], kids,
    )])
}
