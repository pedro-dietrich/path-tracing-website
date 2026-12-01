use leptos::prelude::*;

use crate::i18n::Text;
use crate::preferences::tr;
use crate::data::benchmarks::{
    BENCHMARKS,
    ImplementationResults,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartOrientation {
    Horizontal,
    Vertical,
}

#[component]
pub fn ComparisonChart(
    title: Text,
    #[prop(default = "")]
    unit: &'static str,
    #[prop(optional)]
    translated_unit: Option<Text>,
    metric: fn(&ImplementationResults) -> f64,
    #[prop(default = 2)]
    precision: usize,
    #[prop(default = ChartOrientation::Horizontal)]
    orientation: ChartOrientation,
) -> impl IntoView {
    let max_value = BENCHMARKS
        .iter()
        .flat_map(|benchmark| [
            metric(&benchmark.compute),
            metric(&benchmark.ray_tracing),
        ])
        .fold(0.0_f64, f64::max);

    let scale = if max_value > 0.0 {max_value} else {1.0};

    let orientation_class = match orientation {
        ChartOrientation::Horizontal => "comparison-chart horizontal",
        ChartOrientation::Vertical => "comparison-chart vertical",
    };

    view! {
        <figure class=orientation_class>
            <figcaption class="chart-title">
                <h3>{tr(title)}</h3>
                <span class="chart-unit">
                    {match translated_unit {
                        Some(text) => view! {<span>{tr(text)}</span>}.into_any(),
                        None => view! {<span>{unit}</span>}.into_any(),
                    }}
                </span>
            </figcaption>
            <div class="chart-legend">
                <span>
                    <i class="legend-marker compute"/>
                    "Compute Shaders"
                </span>
                <span>
                    <i class="legend-marker ray-tracing"/>
                    "Ray Tracing Pipeline"
                </span>
            </div>
            <div class="chart-content">
                {BENCHMARKS.into_iter().map(|benchmark| {
                    let compute = metric(&benchmark.compute);
                    let ray_tracing = metric(&benchmark.ray_tracing);

                    view! {
                        <div class="chart-group">
                            <span class="chart-group-label">{benchmark.name}</span>
                            <div class="chart-bars">
                                <ChartBar
                                    value=compute
                                    scale=scale
                                    precision=precision
                                    implementation="compute"
                                    label="Compute Shaders"
                                />
                                <ChartBar
                                    value=ray_tracing
                                    scale=scale
                                    precision=precision
                                    implementation="ray-tracing"
                                    label="Ray Tracing Pipeline"
                                />
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </figure>
    }
}

#[component]
fn ChartBar(
    value: f64,
    scale: f64,
    precision: usize,
    implementation: &'static str,
    label: &'static str,
) -> impl IntoView {
    let percentage = (value / scale * 100.0).clamp(0.0, 100.0);
    let style = format!("--bar-size: {}%;", percentage);
    let formatted_value = format!("{:.*}", precision, value);
    let accessibility_label = format!("{}: {}", label, formatted_value);

    view! {
        <div
            class=format!("chart-bar {}", implementation)
            style=style
            role="img"
            aria-label=accessibility_label
        >
            <div class="chart-bar-fill"/>
            <span class="chart-bar-value" aria-hidden="true">
                {formatted_value}
            </span>
        </div>
    }
}
