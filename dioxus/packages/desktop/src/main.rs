use dioxus::prelude::*;

use ui::Navbar;
use views::{ About, Home };
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(DesktopNavbar)]
    #[route("/")]
    Home {},
    #[route("/about")]
    About {},
}

fn main() {
    dioxus::LaunchBuilder
        ::new()
        .with_cfg(
            desktop!({
                use dioxus::desktop::{ LogicalSize, WindowBuilder };
                dioxus::desktop::Config
                    ::default()
                    .with_disable_context_menu(true)
                    .with_menu(None)
                    .with_window(WindowBuilder::new().with_inner_size(LogicalSize::new(600, 750)))
            })
        )
        .launch(App);
}

#[component]
fn App() -> Element {
    // Build cool things ✌️

    rsx! {
        // Global app resources
        document::Link { rel: "stylesheet", href: asset!("/assets/main.css") }
        Router::<Route> {}
    }
}

/// A desktop-specific Router around the shared `Navbar` component
/// which allows us to use the desktop-specific `Route` enum.
#[component]
fn DesktopNavbar() -> Element {
    rsx! {
        Navbar {
            Link {
                to: Route::Home {},
                "Início"
            }
            Link {
                to: Route::About {},
                "Sobre"
            }
        }

        Outlet::<Route> {}
    }
}
