use dioxus::prelude::*;

#[component]
pub fn Navbar(children: Element) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/styling/navbar.css") }

        div {
            id: "navbar",
            {children}
        }
    }
}
