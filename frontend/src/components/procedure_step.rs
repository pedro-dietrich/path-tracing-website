use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;

#[component]
pub fn ProcedureStep(
    number: usize,
    title: Text,
    description: Text,
) -> impl IntoView {
    view! {
        <li class="procedure-step">
            <span class="procedure-step-number" aria-hidden="true">
                {number}
            </span>
            <div class="procedure-step-content">
                <h3>{tr(title)}</h3>
                <p>{tr(description)}</p>
            </div>
        </li>
    }
}
