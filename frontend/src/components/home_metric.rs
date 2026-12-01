use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;

#[component]
pub fn HomeMetric(
    icon: &'static str,
    title: Text,
    description: Text,
    unit: &'static str,
) -> impl IntoView {
    let icon_style = format!("--icon: url('{}')", icon);

    view! {
        <article class="home-metric">
            <span class="svg-icon" style=icon_style aria-hidden="true" />
            <h3>{tr(title)}</h3>
            <span class="home-metric-unit">{unit}</span>
            <p>{tr(description)}</p>
        </article>
    }
}
