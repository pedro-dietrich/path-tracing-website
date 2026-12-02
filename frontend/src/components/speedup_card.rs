use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;
use crate::data::benchmarks::SceneBenchmark;

#[component]
pub fn SpeedupCard(
    benchmark: SceneBenchmark,
) -> impl IntoView {
    let speedup = format!("{:.2}×", benchmark.speedup());
    let reduction = format!("{:.1}%", benchmark.time_reduction());

    view! {
        <article class="speedup-card">
            <h3>{benchmark.name}</h3>
            <div class="speedup-value">{speedup}</div>
            <span class="speedup-label">{tr(Text::ResultsSpeedup)}</span>
            <div class="speedup-reduction">
                <strong>{reduction}</strong>
                <span>{tr(Text::ResultsTimeReduction)}</span>
            </div>
        </article>
    }
}
