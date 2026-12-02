use leptos::prelude::*;
use crate::i18n::Text;
use crate::preferences::tr;


const AUTHOR_NAME: &str = "Pedro Martins Dietrich";
const ADVISOR_NAME: &str = "Prof. Dr. Ricardo Nakamura";
const INSTITUTION_NAME: &str = "Escola Politécnica da Universidade de São Paulo";
const PROJECT_YEAR: &str = "2026";

const ENGINE_REPOSITORY: &str = "https://github.com/pedro-martins-dietrich/meltdown-engine";
const APPLICATION_REPOSITORY: &str = "https://github.com/pedro-dietrich/path-tracing-on-dedicated-hardware";


#[component]
pub fn About() -> impl IntoView {
    view! {
        <main class="about-page">
            <header class="page-heading">
                <h1>{tr(Text::About)}</h1>
                <p>{tr(Text::AboutDescription)}</p>
            </header>

            <section class="about-section">
                <h2>{tr(Text::AboutAcademicTitle)}</h2>
                <div class="about-academic-grid">
                    <div class="about-academic-content">
                        <h3 class="about-project-title">{tr(Text::HomeTitle)}</h3>
                        <p>{tr(Text::AboutAcademicDescription)}</p>
                        <dl class="about-academic-details">
                            <dt>{tr(Text::AboutAuthor)}</dt>
                            <dd>{AUTHOR_NAME}</dd>
                            <dt>{tr(Text::AboutAdvisor)}</dt>
                            <dd>{ADVISOR_NAME}</dd>
                            <dt>{tr(Text::AboutInstitution)}</dt>
                            <dd>{INSTITUTION_NAME}</dd>
                            <dt>{tr(Text::AboutCourse)}</dt>
                            <dd>{tr(Text::AboutCourseName)}</dd>
                            <dt>{tr(Text::AboutYear)}</dt>
                            <dd>{PROJECT_YEAR}</dd>
                        </dl>
                    </div>
                    <figure class="about-institution">
                        <img
                            src="/images/poli-logo.png"
                            alt=INSTITUTION_NAME
                            loading="lazy"
                        />
                        <figcaption>{INSTITUTION_NAME}</figcaption>
                    </figure>
                </div>
            </section>

            <section class="about-section">
                <h2>{tr(Text::AboutSourceCodeTitle)}</h2>
                <p>{tr(Text::AboutSourceCodeDescription)}</p>
                <div class="about-repositories">
                    <article class="about-repository">
                        <span
                            class="svg-icon about-repository-icon"
                            style="--icon: url('/icons/gear.svg')"
                            aria-hidden="true"
                        />
                        <div class="about-repository-content">
                            <h3>"Meltdown Engine"</h3>
                            <p>{tr(Text::AboutEngineDescription)}</p>
                            <RepositoryLink
                                href=ENGINE_REPOSITORY
                                label=Text::AboutEngineRepository
                            />
                        </div>
                    </article>
                    <article class="about-repository">
                        <span
                            class="svg-icon about-repository-icon"
                            style="--icon: url('/icons/code.svg')"
                            aria-hidden="true"
                        />
                        <div class="about-repository-content">
                            <h3>{tr(Text::AboutApplicationTitle)}</h3>
                            <p>{tr(Text::AboutApplicationDescription)}</p>
                            <RepositoryLink
                                href=APPLICATION_REPOSITORY
                                label=Text::AboutApplicationRepository
                            />
                        </div>
                    </article>
                </div>
            </section>

            <section class="about-section">
                <h2>{tr(Text::AboutTechnologiesTitle)}</h2>
                <p>{tr(Text::AboutTechnologiesDescription)}</p>
                <div class="about-technologies-grid">
                    <TechnologyCard
                        name="C++"
                        logo="/images/cpp-logo.svg"
                        description=Text::AboutCppDescription
                        website="https://isocpp.org/"
                    />
                    <TechnologyCard
                        name="Vulkan"
                        logo="/images/vulkan-logo.png"
                        description=Text::AboutVulkanDescription
                        website="https://www.vulkan.org/"
                    />
                    <TechnologyCard
                        name="GLSL"
                        logo="/images/unofficial-glsl-logo.svg"
                        description=Text::AboutGlslDescription
                        website="https://github.com/KhronosGroup/GLSL"
                    />
                </div>
            </section>
        </main>
    }
}

#[component]
fn RepositoryLink(href: &'static str, label: Text) -> impl IntoView {
    view! {
        <Show when=move || !href.is_empty()>
            <a
                class="about-repository-link"
                href=href
                target="_blank"
                rel="noopener noreferrer"
            >
                {tr(label)}
                <span aria-hidden="true">"↗"</span>
            </a>
        </Show>
    }
}

#[component]
fn TechnologyCard(
    name: &'static str,
    logo: &'static str,
    description: Text,
    website: &'static str,
) -> impl IntoView {
    view! {
        <a
            class="about-technology"
            href=website
            target="_blank"
            rel="noopener noreferrer"
        >
            <img
                src=logo
                alt=""
                loading="lazy"
            />
            <h3>{name}</h3>
            <p>{tr(description)}</p>
        </a>
    }
}
