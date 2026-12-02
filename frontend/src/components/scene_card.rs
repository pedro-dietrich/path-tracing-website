use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;
use crate::components::LocalizedImage;

#[component]
pub fn SceneCard(
    title: &'static str,
    image: &'static str,
    description: Text,
    #[prop(default = false)]
    localized: bool,
    #[prop(default = true)]
    expandable: bool,
) -> impl IntoView {
    view! {
        <article class="scene-card">
            <LocalizedImage
                image=image
                alt=move || title
                class="scene-card-image"
                localized=localized
                expandable=expandable
            />
            <div class="scene-card-content">
                <h3>{title}</h3>
                <p>{tr(description)}</p>
            </div>
        </article>
    }
}
