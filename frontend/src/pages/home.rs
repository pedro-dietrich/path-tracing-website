use leptos::prelude::*;

use crate::components::home_hero::HomeHero;
use crate::components::home_metric::HomeMetric;
use crate::i18n::Text;
use crate::preferences::tr;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <main class="home-page">
            <HomeHero />

            <section class="home-section home-context">
                <h2>{tr(Text::HomeContextTitle)}</h2>
                <div class="home-prose">
                    <p>{tr(Text::HomeContextDescription1)}</p>
                    <p>{tr(Text::HomeContextDescription2)}</p>
                </div>
                <div class="home-research-question">
                    <p>{tr(Text::HomeContextQuestion)}</p>
                </div>
            </section>

            <section class="home-section">
                <h2>{tr(Text::HomeApproachesTitle)}</h2>
                <p class="home-section-description">{tr(Text::HomeApproachesDescription)}</p>
                <div class="home-approaches-grid">
                    <article class="home-approach-card compute">
                        <img
                            class="home-approach-image"
                            src="/images/home/compute.svg"
                            alt=""
                            loading="lazy"
                        />
                        <span class="home-approach-subtitle">{tr(Text::HomeComputeSubtitle)}</span>
                        <h3>{tr(Text::HomeComputeTitle)}</h3>
                        <p>{tr(Text::HomeComputeDescription)}</p>
                    </article>
                    <article class="home-approach-card ray-tracing">
                        <img
                            class="home-approach-image"
                            src="/images/home/ray-tracing.svg"
                            alt=""
                            loading="lazy"
                        />
                        <span class="home-approach-subtitle">{tr(Text::HomeRayTracingSubtitle)}</span>
                        <h3>{tr(Text::HomeRayTracingTitle)}</h3>
                        <p>{tr(Text::HomeRayTracingDescription)}</p>
                    </article>
                </div>
            </section>

            <section class="home-section">
                <h2>{tr(Text::HomeResearchTitle)}</h2>
                <p class="home-section-description">{tr(Text::HomeResearchDescription)}</p>
                <div class="home-metrics-grid">
                    <HomeMetric
                        icon="/icons/timer.svg"
                        title=Text::HomeMetricTimeTitle
                        description=Text::HomeMetricTimeDescription
                        unit="ms"
                    />
                    <HomeMetric
                        icon="/icons/gauge.svg"
                        title=Text::HomeMetricSamplesTitle
                        description=Text::HomeMetricSamplesDescription
                        unit="samples/s"
                    />
                    <HomeMetric
                        icon="/icons/memory.svg"
                        title=Text::HomeMetricMemoryTitle
                        description=Text::HomeMetricMemoryDescription
                        unit="MB"
                    />
                </div>
            </section>
        </main>
    }
}
