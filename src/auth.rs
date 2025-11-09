use dioxus::fullstack::MultipartFormData;
use dioxus::prelude::*;

#[post("/api/login")]
pub async fn login(mut form: MultipartFormData) -> Result<()> {
    while let Ok(Some(field)) = form.next_field().await {
        let name = field.name().unwrap_or("<none>").to_string();
        let value = field.text().await?;

        println!("Name: {}, Value: {}", name, value);
    }

    Ok(())
}
