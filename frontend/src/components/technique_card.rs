use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;

#[component]
pub fn TechniqueCard(title: Text, description: Text) -> impl IntoView {
    view! {
        <article class="technique-card">
            <h4>{tr(title)}</h4>
            <p>{tr(description)}</p>
        </article>
    }
}
