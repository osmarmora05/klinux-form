use dioxus::prelude::*;

#[component]
pub fn MyInput(
    id: &'static str,
    name: &'static str,
    type_input: &'static str,
    for_label: &'static str,
    text_label: &'static str,
    placeholder: &'static str,
    is_required: bool,
) -> Element {
    rsx! {
        div {
            label {
                for: "{for_label}",
                class: "block mb-2 text-sm font-medium",
                "{text_label}"
            }
            input {
                id: "{id}",
                name: "{name}",
                r#type: "{type_input}",
                placeholder: "{placeholder}",
                class: "border border-[#262626] rounded-md p-2 w-full",
                required: is_required
            }
        }
    }
}
