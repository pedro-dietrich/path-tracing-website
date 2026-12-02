use leptos::prelude::*;
use crate::i18n::Text;
use crate::preferences::tr;
use crate::components::{TechnicalFigure, TechniqueCard};

#[component]
pub fn Implementation() -> impl IntoView {
    view! {
        <main class="implementation-page">
            <header class="page-heading">
                <h1>{tr(Text::Implementation)}</h1>
                <p>{tr(Text::ImplementationDescription)}</p>
            </header>

            <section class="implementation-section">
                <h2>{tr(Text::ImplementationArchitectureTitle)}</h2>
                <div class="implementation-split">
                    <div class="implementation-prose">
                        <p>{tr(Text::ImplementationArchitectureDescription1)}</p>
                        <p>{tr(Text::ImplementationArchitectureDescription2)}</p>
                    </div>
                    <TechnicalFigure
                        image="/images/system-architecture.png"
                        caption=Text::ImplementationArchitectureCaption
                    />
                </div>
            </section>

            <section class="implementation-section">
                <h2>{tr(Text::ImplementationPathTracingTitle)}</h2>
                <div class="implementation-split reverse">
                    <div class="implementation-prose">
                        <p>{tr(Text::ImplementationPathTracingDescription1)}</p>
                        <p>{tr(Text::ImplementationPathTracingDescription2)}</p>
                    </div>
                    <TechnicalFigure
                        image="/images/path-tracing.png"
                        caption=Text::ImplementationPathTracingCaption
                    />
                </div>

                <h3 class="implementation-subheading">{tr(Text::ImplementationTechniquesTitle)}</h3>
                <div class="implementation-techniques-grid">
                    <TechniqueCard
                        title=Text::ImplementationMonteCarloTitle
                        description=Text::ImplementationMonteCarloDescription
                    />
                    <TechniqueCard
                        title=Text::ImplementationBrdfTitle
                        description=Text::ImplementationBrdfDescription
                    />
                    <TechniqueCard
                        title=Text::ImplementationImportanceSamplingTitle
                        description=Text::ImplementationImportanceSamplingDescription
                    />
                    <TechniqueCard
                        title=Text::ImplementationAccelerationTitle
                        description=Text::ImplementationAccelerationDescription
                    />
                    <TechniqueCard
                        title=Text::ImplementationRussianRouletteTitle
                        description=Text::ImplementationRussianRouletteDescription
                    />
                    <TechniqueCard
                        title=Text::ImplementationAccumulationTitle
                        description=Text::ImplementationAccumulationDescription
                    />
                </div>
            </section>

            <section class="implementation-section compute-section">
                <h2 class="implementation-approach-heading">{tr(Text::ImplementationComputeTitle)}</h2>
                <p>{tr(Text::ImplementationComputeDescription)}</p>

                <h3 class="implementation-subheading">{tr(Text::ImplementationBvhTitle)}</h3>
                <div class="implementation-split">
                    <div class="implementation-prose">
                        <p>{tr(Text::ImplementationBvhDescription1)}</p>
                        <p>{tr(Text::ImplementationBvhDescription2)}</p>
                    </div>
                    <TechnicalFigure
                        image="/images/bvh-construction.png"
                        caption=Text::ImplementationBvhCaption
                        localized=true
                    />
                </div>

                <h3 class="implementation-subheading">{tr(Text::ImplementationTraversalTitle)}</h3>
                <div class="implementation-split reverse">
                    <div class="implementation-prose">
                        <p>{tr(Text::ImplementationTraversalDescription1)}</p>
                        <p>{tr(Text::ImplementationTraversalDescription2)}</p>
                    </div>
                    <TechnicalFigure
                        image="/images/bvh-traversal.svg"
                        caption=Text::ImplementationTraversalCaption
                        localized=true
                    />
                </div>
            </section>

            <section class="implementation-section ray-tracing-section">
                <h2 class="implementation-approach-heading">{tr(Text::ImplementationRayTracingTitle)}</h2>
                <p>{tr(Text::ImplementationRayTracingDescription)}</p>

                <h3 class="implementation-subheading">{tr(Text::ImplementationAccelerationStructuresTitle)}</h3>
                <p>{tr(Text::ImplementationAccelerationStructuresDescription)}</p>

                <h3 class="implementation-subheading">{tr(Text::ImplementationPipelineTitle)}</h3>
                <div class="implementation-split">
                    <div class="implementation-prose">
                        <p>{tr(Text::ImplementationPipelineDescription)}</p>
                        <dl class="implementation-shader-list">
                            <dt>
                                "Ray Generation Shader"
                                <code>".rgen"</code>
                            </dt>
                            <dd>{tr(Text::ImplementationRayGenerationDescription)}</dd>
                            <dt>
                                "Closest Hit Shader"
                                <code>".rchit"</code>
                            </dt>
                            <dd>{tr(Text::ImplementationClosestHitDescription)}</dd>
                            <dt>
                                "Miss Shader"
                                <code>".rmiss"</code>
                            </dt>
                            <dd>{tr(Text::ImplementationMissDescription)}</dd>
                        </dl>
                    </div>
                    <TechnicalFigure
                        image="/images/ray-tracing-pipeline.png"
                        caption=Text::ImplementationPipelineCaption
                        expandable=false
                    />
                </div>
            </section>

            <section class="implementation-section">
                <h2>{tr(Text::ImplementationComparisonTitle)}</h2>
                <p>{tr(Text::ImplementationComparisonDescription)}</p>
                <div class="implementation-table-wrapper">
                    <table class="implementation-table">
                        <thead>
                            <tr>
                                <th scope="col">{tr(Text::ImplementationComparisonFeature)}</th>
                                <th scope="col" class="implementation-compute-column">
                                    "Compute Shaders"
                                </th>
                                <th scope="col" class="implementation-rt-column">
                                    "Ray Tracing Pipeline"
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <th scope="row">{tr(Text::ImplementationComparisonStructure)}</th>
                                <td>"BVH4"</td>
                                <td>{tr(Text::ImplementationComparisonRtStructure)}</td>
                            </tr>
                            <tr>
                                <th scope="row">{tr(Text::ImplementationComparisonOrganization)}</th>
                                <td>{tr(Text::ImplementationComparisonComputeOrganization)}</td>
                                <td>"BLAS / TLAS"</td>
                            </tr>
                            <tr>
                                <th scope="row">{tr(Text::ImplementationComparisonConstruction)}</th>
                                <td>{tr(Text::ImplementationComparisonComputeBuild)}</td>
                                <td>{tr(Text::ImplementationComparisonRtBuild)}</td>
                            </tr>
                            <tr>
                                <th scope="row">{tr(Text::ImplementationComparisonTraversal)}</th>
                                <td>{tr(Text::ImplementationComparisonComputeTraversal)}</td>
                                <td>{tr(Text::ImplementationComparisonRtTraversal)}</td>
                            </tr>
                            <tr>
                                <th scope="row">{tr(Text::ImplementationComparisonIntersection)}</th>
                                <td>{tr(Text::ImplementationComparisonComputeIntersection)}</td>
                                <td>{tr(Text::ImplementationComparisonRtIntersection)}</td>
                            </tr>
                            <tr>
                                <th scope="row">{tr(Text::ImplementationComparisonHardware)}</th>
                                <td>{tr(Text::ImplementationComparisonComputeHardware)}</td>
                                <td>{tr(Text::ImplementationComparisonRtHardware)}</td>
                            </tr>
                            <tr>
                                <th scope="row">{tr(Text::ImplementationComparisonControl)}</th>
                                <td>{tr(Text::ImplementationComparisonComputeControl)}</td>
                                <td>{tr(Text::ImplementationComparisonRtControl)}</td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </section>
        </main>
    }
}
