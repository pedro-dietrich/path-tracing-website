use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;

#[component]
pub fn SceneCard(
    title: &'static str,
    image: &'static str,
    description: Text,
) -> impl IntoView {
    view! {
        <article class="scene-card">
            <img
                class="scene-card-image"
                src=image
                alt=title
                loading="lazy"
            />
            <div class="scene-card-content">
                <h3>{title}</h3>
                <p>{tr(description)}</p>
            </div>
        </article>
    }
}
