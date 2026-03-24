// src/main.rs
use dioxus::prelude::*;
use dioxus_primitives::select::{
    Select, SelectItemIndicator, SelectList, SelectOption, SelectTrigger, SelectValue,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Select::<String> {
            placeholder: "Select a fruit...",
            SelectTrigger {
                SelectValue {}
            }
            SelectList {
                SelectOption::<String> {
                    index: 0usize,
                    value: "apple",
                    "Apple"
                    SelectItemIndicator { "✓" }
                }
            }
        }
    }
}
