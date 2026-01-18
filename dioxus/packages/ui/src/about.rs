use dioxus::prelude::*;

#[component]
pub fn About() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/styling/about.css") }

        div {
            id: "about",

            // Content
            h1 { "Sobre esse projeto" }
            p { "Esse aplicativo de calculadora de volume de vasos de plantas foi desenvolvido para ajudar os usuários a calcular o volume de diferentes vasos de plantas de forma rápida e precisa." }
            p { "Ele suporta vários formatos de vasos, incluindo cilíndricos, cônicos e esféricos, permitindo que os usuários insiram as dimensões necessárias para obter o volume correspondente."  }
            p { "Já usei outras calculadoras, mas só ofereciam 3 formatos diferentes. Então decidi criar esta para oferecer mais opções e maior precisão." }
            p { "Espero que este aplicativo seja útil para você e facilite o cuidado com suas plantas!" }
            p { "Se você tiver alguma dúvida ou sugestão, sinta-se à vontade para entrar em contato." }
            p { "Obrigado por usar o aplicativo!" }
        }
    }
}
