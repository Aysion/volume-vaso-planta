use dioxus::prelude::*;
use ui;

#[component]
pub fn Home() -> Element {
    rsx! {
        ui::Form {}
        ui::About {}
    }
}
