use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;
use crate::components::LocalizedImage;

#[component]
pub fn TechnicalFigure(
    image: &'static str,
    caption: Text,
    #[prop(default = false)]
    localized: bool,
    #[prop(default = true)]
    expandable: bool,
) -> impl IntoView {
    view! {
        <figure class="technical-figure">
            <LocalizedImage
                image=image
                alt=tr(caption)
                class="technical-figure-image"
                localized=localized
                expandable=expandable
            />
            <figcaption>{tr(caption)}</figcaption>
        </figure>
    }
}
