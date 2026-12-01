use leptos::prelude::*;

#[component]
pub fn HeatmapCard(
    title: &'static str,
    image: &'static str,
) -> impl IntoView {
    view! {
        <figure class="heatmap-card">
            <img
                src=image
                alt=title
                loading="lazy"
            />
            <figcaption>{title}</figcaption>
        </figure>
    }
}
