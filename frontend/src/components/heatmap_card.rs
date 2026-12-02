use leptos::prelude::*;

use crate::components::LocalizedImage;

#[component]
pub fn HeatmapCard(
    title: &'static str,
    image: &'static str,
    #[prop(default = false)]
    localized: bool,
    #[prop(default = true)]
    expandable: bool,
) -> impl IntoView {
    view! {
        <figure class="heatmap-card">
            <LocalizedImage
                image=image
                alt=move || title
                class="heatmap-card-image"
                localized=localized
                expandable=expandable
            />
            <figcaption>{title}</figcaption>
        </figure>
    }
}
