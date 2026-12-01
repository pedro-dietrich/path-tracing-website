#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    PtBr
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-BR"
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "pt-BR" => Self::PtBr,
            _ => Self::En
        }
    }
}

#[derive(Clone, Copy)]
pub enum Text {
    NavbarTitle,
    NavbarSubtitle,
    Home,
    HomeLabel,
    HomeTitle,
    HomeDescription,
    HomeImageCaption,
    HomeContextTitle,
    HomeContextDescription1,
    HomeContextDescription2,
    HomeContextQuestion,
    HomeApproachesTitle,
    HomeApproachesDescription,
    HomeComputeTitle,
    HomeComputeSubtitle,
    HomeComputeDescription,
    HomeRayTracingTitle,
    HomeRayTracingSubtitle,
    HomeRayTracingDescription,
    HomeResearchTitle,
    HomeResearchDescription,
    HomeMetricTimeTitle,
    HomeMetricTimeDescription,
    HomeMetricSamplesTitle,
    HomeMetricSamplesDescription,
    HomeMetricMemoryTitle,
    HomeMetricMemoryDescription,
    Methodology,
    Results,
    Implementation,
    About,
    MethodologyDescription,
    ResultsDescription,
    ImplementationDescription,
    AboutDescription,
    ThemeToggle
}

pub fn translate(lang: Language, key: Text) -> &'static str {
    use Text::*;

    match (lang, key) {
        (Language::En, NavbarTitle) => "GPU Path Tracing",
        (Language::PtBr, NavbarTitle) => "GPU Path Tracing",
        (Language::En, NavbarSubtitle) => "Graduation Project",
        (Language::PtBr, NavbarSubtitle) => "Trabalho de Conclusão de Curso",

        (Language::En, Home) => "Home",
        (Language::PtBr, Home) => "Início",
        (Language::En, HomeLabel) => "Computer Engineering Graduation Project",
        (Language::PtBr, HomeLabel) => "Projeto de Formatura em Engenharia de Computação",
        (Language::En, HomeTitle) => "Performance Analysis of Hardware-Accelerated Path Tracing",
        (Language::PtBr, HomeTitle) => "Análise de Desempenho de Path Tracing Acelerado por Hardware Dedicado",
        (Language::En, HomeDescription) => "An investigation into the impact of specialized ray tracing hardware on the performance of physically based rendering.",
        (Language::PtBr, HomeDescription) => "Uma investigação sobre o impacto do hardware especializado em Ray Tracing no desempenho da renderização fisicamente baseada.",
        (Language::En, HomeImageCaption) => "Image rendered using the system developed in this project.",
        (Language::PtBr, HomeImageCaption) => "Imagem renderizada pelo sistema desenvolvido neste projeto.",

        (Language::En, HomeContextTitle) => "The challenge of realistic rendering",
        (Language::PtBr, HomeContextTitle) => "O desafio da renderização realista",
        (Language::En, HomeContextDescription1) => "Path Tracing is a rendering technique that simulates the propagation of light and its interactions with objects in a virtual environment. By reproducing phenomena such as reflections, shadows and indirect illumination, this technique enables the generation of highly realistic images.",
        (Language::PtBr, HomeContextDescription1) => "Path Tracing é uma técnica de renderização que simula a propagação da luz e suas interações com objetos em um ambiente virtual. Ao reproduzir fenômenos como reflexos, sombras e iluminação indireta, essa técnica permite a geração de imagens com elevado grau de realismo.",
        (Language::En, HomeContextDescription2) => "However, simulating these interactions requires a large number of computational operations. Modern graphics processing units (GPUs) incorporate specialized hardware capable of accelerating some of these operations, introducing new possibilities for improving rendering performance.",
        (Language::PtBr, HomeContextDescription2) => "Entretanto, a simulação dessas interações exige uma grande quantidade de operações computacionais. Unidades de processamento gráfico (GPUs) modernas incorporam hardware especializado capaz de acelerar parte dessas operações, introduzindo novas possibilidades para melhorar o desempenho da renderização.",
        (Language::En, HomeContextQuestion) => "What is the actual performance impact of dedicated ray tracing hardware?",
        (Language::PtBr, HomeContextQuestion) => "Qual é o impacto efetivo do hardware dedicado a Ray Tracing no desempenho da renderização?",

        (Language::En, HomeApproachesTitle) => "Two approaches, one algorithm",
        (Language::PtBr, HomeApproachesTitle) => "Duas abordagens, um mesmo algoritmo",
        (Language::En, HomeApproachesDescription) => "To investigate the impact of dedicated hardware, two Path Tracing implementations were developed using the Vulkan graphics API. Both approaches share the same rendering algorithm and are evaluated under equivalent experimental conditions.",
        (Language::PtBr, HomeApproachesDescription) => "Para investigar o impacto do hardware dedicado, foram desenvolvidas duas implementações de Path Tracing utilizando a API gráfica Vulkan. Ambas compartilham o mesmo algoritmo de renderização e são avaliadas sob condições experimentais equivalentes.",
        (Language::En, HomeComputeTitle) => "General-purpose hardware",
        (Language::PtBr, HomeComputeTitle) => "Hardware de propósito geral",
        (Language::En, HomeComputeSubtitle) => "Compute Shaders",
        (Language::PtBr, HomeComputeSubtitle) => "Compute Shaders",
        (Language::En, HomeComputeDescription) => "In this approach, all stages of the algorithm are executed by general-purpose GPU processing units, including acceleration structure traversal and ray intersection tests.",
        (Language::PtBr, HomeComputeDescription) => "Nesta abordagem, todas as etapas do algoritmo são executadas pelas unidades de processamento de propósito geral da GPU, incluindo a travessia das estruturas de aceleração e os testes de intersecção de raios.",
        (Language::En, HomeRayTracingTitle) => "Specialized hardware",
        (Language::PtBr, HomeRayTracingTitle) => "Hardware especializado",
        (Language::En, HomeRayTracingSubtitle) => "Ray Tracing Pipeline",
        (Language::PtBr, HomeRayTracingSubtitle) => "Ray Tracing Pipeline",
        (Language::En, HomeRayTracingDescription) => "This approach uses the Vulkan Ray Tracing Pipeline to take advantage of specialized GPU hardware, accelerating ray intersection operations while retaining general-purpose processing for the remaining stages of the algorithm.",
        (Language::PtBr, HomeRayTracingDescription) => "Esta abordagem utiliza o pipeline de Ray Tracing do Vulkan para aproveitar o hardware especializado da GPU, acelerando as operações de intersecção de raios e mantendo o processamento de propósito geral nas demais etapas do algoritmo.",

        (Language::En, HomeResearchTitle) => "What does this project investigate?",
        (Language::PtBr, HomeResearchTitle) => "O que este projeto investiga?",
        (Language::En, HomeResearchDescription) => "The project aims to quantify the performance differences between the two approaches and investigate how scene complexity and rendering workload influence the benefits provided by specialized hardware. The comparison is based on experimental measurements obtained from different virtual environments.",
        (Language::PtBr, HomeResearchDescription) => "O projeto busca quantificar as diferenças de desempenho entre as duas abordagens e investigar como a complexidade dos cenários e a carga de trabalho da renderização influenciam os benefícios proporcionados pelo hardware especializado. A comparação é fundamentada em medições experimentais obtidas em diferentes ambientes virtuais.",
        (Language::En, HomeMetricTimeTitle) => "Execution time",
        (Language::PtBr, HomeMetricTimeTitle) => "Tempo de execução",
        (Language::En, HomeMetricTimeDescription) => "Time required by the GPU to perform the rendering operations.",
        (Language::PtBr, HomeMetricTimeDescription) => "Tempo necessário para a GPU executar as operações de renderização.",
        (Language::En, HomeMetricSamplesTitle) => "Sampling throughput",
        (Language::PtBr, HomeMetricSamplesTitle) => "Taxa de amostragem",
        (Language::En, HomeMetricSamplesDescription) => "Number of rendering samples processed per unit of time.",
        (Language::PtBr, HomeMetricSamplesDescription) => "Quantidade de amostras de renderização processadas por unidade de tempo.",
        (Language::En, HomeMetricMemoryTitle) => "Memory usage",
        (Language::PtBr, HomeMetricMemoryTitle) => "Consumo de memória",
        (Language::En, HomeMetricMemoryDescription) => "Graphics memory required by each implementation.",
        (Language::PtBr, HomeMetricMemoryDescription) => "Memória gráfica necessária para cada implementação.",

        (Language::En, Methodology) => "Methodology",
        (Language::PtBr, Methodology) => "Metodologia",

        (Language::En, Results) => "Results",
        (Language::PtBr, Results) => "Resultados",

        (Language::En, Implementation) => "Implementation",
        (Language::PtBr, Implementation) => "Implementação",

        (Language::En, About) => "About",
        (Language::PtBr, About) => "Sobre",

        (Language::En, MethodologyDescription) =>
            "Comparison of rendering pipelines and optimizations.",
        (Language::PtBr, MethodologyDescription) =>
            "Comparação de pipelines de renderização e otimizações.",

        (Language::En, ResultsDescription) =>
            "Performance benchmarks and comparisons.",
        (Language::PtBr, ResultsDescription) =>
            "Testes de desempenho e comparações.",

        (Language::En, ImplementationDescription) =>
            "Technical details of the Vulkan path tracer.",
        (Language::PtBr, ImplementationDescription) =>
            "Detalhes técnicos do path tracer em Vulkan.",

        (Language::En, AboutDescription) =>
            "Computer Engineering graduation project.",
        (Language::PtBr, AboutDescription) =>
            "Trabalho de conclusão de curso em Engenharia de Computação.",

        (Language::En, ThemeToggle) => "Toggle theme",
        (Language::PtBr, ThemeToggle) => "Alternar tema",
    }
}
