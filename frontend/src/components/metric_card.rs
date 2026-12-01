use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;

#[component]
pub fn MetricCard(
    icon: &'static str,
    title: Text,
    description: Text,
    unit: &'static str,
) -> impl IntoView {
    let icon_style = format!("--icon: url('{}')", icon);

    view! {
        <article class="metric-card">
            <span
                class="svg-icon metric-card-icon"
                style=icon_style
                aria-hidden="true"
            />
            <div class="metric-card-heading">
                <h3>{tr(title)}</h3>
                <span class="metric-card-unit">{unit}</span>
            </div>
            <p>{tr(description)}</p>
        </article>
    }
}
