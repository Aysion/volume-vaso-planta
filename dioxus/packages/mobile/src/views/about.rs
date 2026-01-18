use dioxus::prelude::*;
use ui;

#[component]
pub fn About() -> Element {
    rsx! {
        ui::About {}
    }
}
