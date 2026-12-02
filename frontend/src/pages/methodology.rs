use leptos::prelude::*;
use crate::i18n::Text;
use crate::preferences::tr;
use crate::components::{SceneCard, ProcedureStep, MetricCard};

#[component]
pub fn Methodology() -> impl IntoView {
    view! {
        <main class="methodology-page">
            <header class="page-heading">
                <h1>{tr(Text::Methodology)}</h1>
                <p>{tr(Text::MethodologyDescription)}</p>
            </header>
            <ExperimentalApproach />
            <EvaluationScenes />
            <ExperimentalProcedure />
            <PerformanceMetrics />
        </main>
    }
}

#[component]
fn ExperimentalApproach() -> impl IntoView {
    view! {
        <section class="methodology-section">
            <h2>{tr(Text::MethodologyApproachTitle)}</h2>
            <div class="methodology-prose">
                <p>{tr(Text::MethodologyApproachDescription1)}</p>
                <p>{tr(Text::MethodologyApproachDescription2)}</p>
            </div>
        </section>
    }
}

#[component]
fn EvaluationScenes() -> impl IntoView {
    view! {
        <section class="methodology-section">
            <h2>{tr(Text::MethodologyScenesTitle)}</h2>
            <p>{tr(Text::MethodologyScenesDescription)}</p>
            <div class="methodology-scenes-grid">
                <SceneCard
                    title="Cornell Box"
                    image="/images/cornell-box.png"
                    description=Text::MethodologyCornellDescription
                />
                <SceneCard
                    title="Stanford Dragon"
                    image="/images/stanford-dragon.png"
                    description=Text::MethodologyDragonDescription
                />
                <SceneCard
                    title="Sponza Atrium"
                    image="/images/sponza-atrium.png"
                    description=Text::MethodologySponzaDescription
                />
            </div>
        </section>
    }
}

#[component]
fn ExperimentalProcedure() -> impl IntoView {
    view! {
        <section class="methodology-section">
            <h2>{tr(Text::MethodologyProcedureTitle)}</h2>
            <p>{tr(Text::MethodologyProcedureDescription)}</p>
            <ol class="methodology-procedure">
                <ProcedureStep
                    number=1
                    title=Text::MethodologyStepSetupTitle
                    description=Text::MethodologyStepSetupDescription
                />
                <ProcedureStep
                    number=2
                    title=Text::MethodologyStepExecutionTitle
                    description=Text::MethodologyStepExecutionDescription
                />
                <ProcedureStep
                    number=3
                    title=Text::MethodologyStepMeasurementTitle
                    description=Text::MethodologyStepMeasurementDescription
                />
                <ProcedureStep
                    number=4
                    title=Text::MethodologyStepAnalysisTitle
                    description=Text::MethodologyStepAnalysisDescription
                />
            </ol>
        </section>
    }
}

#[component]
fn PerformanceMetrics() -> impl IntoView {
    view! {
        <section class="methodology-section">
            <h2>{tr(Text::MethodologyMetricsTitle)}</h2>
            <p>{tr(Text::MethodologyMetricsDescription)}</p>
            <div class="methodology-metrics-grid">
                <MetricCard
                    icon="/icons/cpu.svg"
                    title=Text::MethodologyGpuTimeTitle
                    description=Text::MethodologyGpuTimeDescription
                    unit="ms"
                />
                <MetricCard
                    icon="/icons/timer.svg"
                    title=Text::MethodologyFrameTimeTitle
                    description=Text::MethodologyFrameTimeDescription
                    unit="ms"
                />
                <MetricCard
                    icon="/icons/gauge.svg"
                    title=Text::MethodologyThroughputTitle
                    description=Text::MethodologyThroughputDescription
                    unit="samples/s"
                />
                <MetricCard
                    icon="/icons/memory.svg"
                    title=Text::MethodologyMemoryTitle
                    description=Text::MethodologyMemoryDescription
                    unit="MB"
                />
            </div>
            <div class="methodology-statistics">
                <h3>{tr(Text::MethodologyStatisticsTitle)}</h3>
                <p>{tr(Text::MethodologyStatisticsDescription)}</p>
            </div>
        </section>
    }
}
