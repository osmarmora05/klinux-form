pub mod auth;
mod components;

use auth::login;
use components::my_input::MyInput;

use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Form {}
    }
}

#[component]
pub fn Form() -> Element {
    rsx! {
        main {
            class: "flex justify-center items-center h-screen",
            form {
                onsubmit: move |evt: FormEvent | async move {
                    // Prevent the browser from navigating away.
                    evt.prevent_default();

                    login(evt.into()).await.unwrap();

                },
                class: "p-8 border border-[#262626] rounded-md flex flex-col gap-y-6 h-fit",
                header {
                    h1 {
                        class: "mb-3 font-medium",
                        "Ingrese a su cuenta"
                    }
                    h2 {
                        class: "text-muted-foreground text-sm leading-normal font-normal",
                        "Ingrese su correo electrónico a continuación para iniciar sesión en su cuenta"
                    }
                }
                section {
                    class: "flex justify-center flex-col gap-y-4",
                    MyInput {
                        id: "email",
                        name: "email",
                        type_input: "email",
                        for_label: "email",
                        text_label: "Email",
                        placeholder: "m@example.com",
                        is_required: true
                    }
                    MyInput {
                        id: "password",
                        name: "password",
                        type_input: "password",
                        for_label: "password",
                        text_label: "Password",
                        placeholder: "*********",
                        is_required: true
                    }
                }
                button {
                    class: "bg-white text-black p-2 rounded-md text-sm font-medium",
                    "Iniciar sesión"
                }
            }
        }
    }
}
