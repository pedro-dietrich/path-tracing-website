use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;

#[component]
pub fn HomeHero() -> impl IntoView {
    view! {
        <section class="home-hero">
            <div class="home-hero-content">
                <span class="home-label">{tr(Text::HomeLabel)}</span>
                <h1>{tr(Text::HomeTitle)}</h1>
                <p class="home-hero-description">{tr(Text::HomeDescription)}</p>
            </div>
            <figure class="home-hero-image">
                <img
                    src="/images/sponza-atrium.png"
                    alt=tr(Text::HomeImageCaption)
                    fetchpriority="high"
                    width="1920"
                    height="1080"
                />
                <figcaption>{tr(Text::HomeImageCaption)}</figcaption>
            </figure>
        </section>
    }
}
