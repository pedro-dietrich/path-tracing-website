use leptos::prelude::*;
use crate::i18n::Text;
use crate::preferences::tr;
use crate::components::{
    SpeedupCard,
    ComparisonChart,
    ChartOrientation,
    HeatmapCard,
};
use crate::data::benchmarks::{
    BENCHMARKS,
    ImplementationResults,
};

#[component]
pub fn Results() -> impl IntoView {
    view! {
        <main class="results-page">
            <header class="page-heading">
                <h1>{tr(Text::Results)}</h1>
                <p>{tr(Text::ResultsDescription)}</p>
            </header>

            <section class="results-section">
                <h2>{tr(Text::ResultsOverviewTitle)}</h2>
                <p>{tr(Text::ResultsOverviewDescription)}</p>
                <div class="speedup-grid">
                    {BENCHMARKS.into_iter().map(|benchmark| {
                        view! {<SpeedupCard benchmark=benchmark />}
                    }).collect_view()}
                </div>
            </section>

            <section class="results-section">
                <h2>{tr(Text::ResultsPerformanceTitle)}</h2>
                <div class="results-chart-block">
                    <ComparisonChart
                        title=Text::ResultsGpuTimeTitle
                        unit="ms"
                        metric=|result: &ImplementationResults| {result.gpu_mean_ms}
                        precision=2
                    />
                    <p>{tr(Text::ResultsGpuTimeDescription)}</p>
                </div>
                <div class="results-chart-block">
                    <ComparisonChart
                        title=Text::ResultsThroughputTitle
                        translated_unit=Text::ResultsThroughputUnit
                        metric=|result: &ImplementationResults| {result.samples_per_second / 1_000_000.0}
                        precision=2
                    />
                    <p>{tr(Text::ResultsThroughputDescription)}</p>
                </div>
            </section>

            <section class="results-section">
                <h2>{tr(Text::ResultsWorkloadTitle)}</h2>
                <p>{tr(Text::ResultsWorkloadDescription)}</p>
                <div class="results-chart-block">
                    <ComparisonChart
                        title=Text::ResultsRaysTitle
                        translated_unit=Text::ResultsRaysUnit
                        metric=|result: &ImplementationResults| {result.rays_per_sample}
                        precision=3
                        orientation=ChartOrientation::Vertical
                    />
                    <p>{tr(Text::ResultsRaysDescription)}</p>
                </div>
            </section>

            <section class="results-section">
                <h2>{tr(Text::ResultsTraversalTitle)}</h2>
                <p>{tr(Text::ResultsTraversalDescription)}</p>
                <h3>{tr(Text::ResultsHeatmapTitle)}</h3>
                <p>{tr(Text::ResultsHeatmapDescription)}</p>
                <div class="heatmap-grid">
                    {BENCHMARKS.into_iter().map(|benchmark| {
                        view! {
                            <HeatmapCard
                                title=benchmark.name
                                image=benchmark.heatmap
                            />
                        }
                    }).collect_view()}
                </div>
                <div class="heatmap-legend">
                    <span>{tr(Text::ResultsHeatmapLow)}</span>
                    <div class="heatmap-gradient"/>
                    <span>{tr(Text::ResultsHeatmapHigh)}</span>
                </div>
                <p class="results-note">{tr(Text::ResultsTraversalNote)}</p>
            </section>

            <section class="results-section">
                <h2>{tr(Text::ResultsMemoryTitle)}</h2>
                <p>{tr(Text::ResultsMemoryDescription)}</p>
                <div class="results-table-wrapper">
                    <table class="results-table">
                        <thead>
                            <tr>
                                <th>{tr(Text::ResultsMemoryScene)}</th>
                                <th>{tr(Text::ResultsMemorySize)}" (B)"</th>
                                <th>{tr(Text::ResultsMemorySize)}" (MB)"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {BENCHMARKS.into_iter().map(|benchmark| {
                                view! {
                                    <tr>
                                        <th scope="row">{benchmark.name}</th>
                                        <td>{benchmark.bvh4_size_bytes}</td>
                                        <td>{format!("{:.4}", benchmark.bvh4_size_mb())}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
                <p>{tr(Text::ResultsMemoryComment)}</p>
                <p class="results-note">{tr(Text::ResultsMemoryNote)}</p>
            </section>

            <section class="results-section">
                <h2>{tr(Text::ResultsConclusionTitle)}</h2>
                <div class="results-conclusion">
                    <p>{tr(Text::ResultsConclusionDescription1)}</p>
                    <p>{tr(Text::ResultsConclusionDescription2)}</p>
                </div>
            </section>
        </main>
    }
}
