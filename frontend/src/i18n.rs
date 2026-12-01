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
    MethodologyDescription,
    MethodologyApproachTitle,
    MethodologyApproachDescription1,
    MethodologyApproachDescription2,
    MethodologyScenesTitle,
    MethodologyScenesDescription,
    MethodologyCornellDescription,
    MethodologyDragonDescription,
    MethodologySponzaDescription,
    MethodologyProcedureTitle,
    MethodologyProcedureDescription,
    MethodologyStepSetupTitle,
    MethodologyStepSetupDescription,
    MethodologyStepExecutionTitle,
    MethodologyStepExecutionDescription,
    MethodologyStepMeasurementTitle,
    MethodologyStepMeasurementDescription,
    MethodologyStepAnalysisTitle,
    MethodologyStepAnalysisDescription,
    MethodologyMetricsTitle,
    MethodologyMetricsDescription,
    MethodologyGpuTimeTitle,
    MethodologyGpuTimeDescription,
    MethodologyFrameTimeTitle,
    MethodologyFrameTimeDescription,
    MethodologyThroughputTitle,
    MethodologyThroughputDescription,
    MethodologyMemoryTitle,
    MethodologyMemoryDescription,
    MethodologyStatisticsTitle,
    MethodologyStatisticsDescription,
    Results,
    Implementation,
    About,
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
        (Language::En, MethodologyDescription) => "The evaluation is based on a controlled experimental comparison between two Path Tracing implementations, aiming to investigate the performance benefits and limitations of dedicated ray tracing hardware.",
        (Language::PtBr, MethodologyDescription) => "A avaliação é fundamentada em uma comparação experimental controlada entre duas implementações de Path Tracing, buscando investigar os ganhos de desempenho e as limitações do hardware dedicado a Ray Tracing.",

        (Language::En, MethodologyApproachTitle) => "Experimental approach",
        (Language::PtBr, MethodologyApproachTitle) => "Abordagem experimental",
        (Language::En, MethodologyApproachDescription1) => "Both implementations were developed within the same rendering system, using the Vulkan graphics API. The rendering algorithm, material models and scene data are shared between the two approaches, while the mechanisms responsible for ray traversal and intersection differ.",
        (Language::PtBr, MethodologyApproachDescription1) => "Ambas as implementações foram desenvolvidas dentro do mesmo sistema de renderização, utilizando a API gráfica Vulkan. O algoritmo de renderização, os modelos de materiais e os dados dos cenários são compartilhados entre as duas abordagens, enquanto os mecanismos responsáveis pela travessia e intersecção dos raios diferem.",
        (Language::En, MethodologyApproachDescription2) => "To ensure a consistent comparison, both implementations are evaluated on the same hardware, under equivalent rendering configurations, including image resolution, samples per pixel, maximum ray depth and camera positioning.",
        (Language::PtBr, MethodologyApproachDescription2) => "Para garantir uma comparação consistente, ambas as implementações são avaliadas no mesmo hardware, sob configurações equivalentes de renderização, incluindo resolução da imagem, quantidade de amostras por pixel, profundidade máxima dos raios e posicionamento da câmera.",

        (Language::En, MethodologyScenesTitle) => "Evaluation scenes",
        (Language::PtBr, MethodologyScenesTitle) => "Cenários de avaliação",
        (Language::En, MethodologyScenesDescription) => "Three scenes with distinct geometric and lighting characteristics were selected to evaluate the behavior of each implementation under different rendering workloads.",
        (Language::PtBr, MethodologyScenesDescription) => "Foram selecionados três cenários com diferentes características geométricas e de iluminação, permitindo avaliar o comportamento de cada implementação sob diferentes cargas de trabalho de renderização.",
        (Language::En, MethodologyCornellDescription) => "A geometrically simple environment, commonly used to evaluate global illumination algorithms. Its enclosed geometry enables the observation of indirect lighting and color bleeding with a small number of primitives.",
        (Language::PtBr, MethodologyCornellDescription) => "Ambiente geometricamente simples, frequentemente utilizado na avaliação de algoritmos de iluminação global. Sua geometria fechada permite observar a iluminação indireta e a transferência de cores entre superfícies com um número reduzido de primitivas.",
        (Language::En, MethodologyDragonDescription) => "A scene containing a detailed three-dimensional model, allowing the evaluation of ray traversal and intersection operations in a scenario with greater geometric complexity.",
        (Language::PtBr, MethodologyDragonDescription) => "Cenário contendo um modelo tridimensional detalhado, permitindo avaliar as operações de travessia e intersecção de raios em uma situação de maior complexidade geométrica.",
        (Language::En, MethodologySponzaDescription) => "An architectural environment composed of numerous geometric elements and surfaces, representing a more complex rendering workload with multiple light interactions.",
        (Language::PtBr, MethodologySponzaDescription) => "Ambiente arquitetônico composto por diversos elementos geométricos e superfícies, representando uma carga de trabalho de renderização mais complexa, com múltiplas interações da luz.",

        (Language::En, MethodologyProcedureTitle) => "Experimental procedure",
        (Language::PtBr, MethodologyProcedureTitle) => "Procedimento experimental",
        (Language::En, MethodologyProcedureDescription) => "Each scene is evaluated independently using both rendering implementations. The experimental procedure is organized into four stages.",
        (Language::PtBr, MethodologyProcedureDescription) => "Cada cenário é avaliado individualmente utilizando ambas as implementações de renderização. O procedimento experimental é organizado em quatro etapas.",
        (Language::En, MethodologyStepSetupTitle) => "Scene configuration",
        (Language::PtBr, MethodologyStepSetupTitle) => "Configuração do cenário",
        (Language::En, MethodologyStepSetupDescription) => "Load the scene geometry, materials and camera configuration, and prepare the acceleration structures required by each implementation.",
        (Language::PtBr, MethodologyStepSetupDescription) => "Carregamento da geometria, dos materiais e da configuração da câmera, seguido da preparação das estruturas de aceleração necessárias para cada implementação.",
        (Language::En, MethodologyStepExecutionTitle) => "Rendering execution",
        (Language::PtBr, MethodologyStepExecutionTitle) => "Execução da renderização",
        (Language::En, MethodologyStepExecutionDescription) => "Execute the Path Tracing algorithm using fixed rendering parameters throughout the experiment.",
        (Language::PtBr, MethodologyStepExecutionDescription) => "Execução do algoritmo de Path Tracing utilizando parâmetros de renderização fixos ao longo do experimento.",
        (Language::En, MethodologyStepMeasurementTitle) => "Data collection",
        (Language::PtBr, MethodologyStepMeasurementTitle) => "Coleta de dados",
        (Language::En, MethodologyStepMeasurementDescription) => "Record execution times, sampling throughput, graphics memory usage and additional statistics related to the rendering workload.",
        (Language::PtBr, MethodologyStepMeasurementDescription) => "Registro dos tempos de execução, da taxa de processamento de amostras, do consumo de memória gráfica e de estatísticas complementares relacionadas à carga de trabalho da renderização.",
        (Language::En, MethodologyStepAnalysisTitle) => "Data analysis",
        (Language::PtBr, MethodologyStepAnalysisTitle) => "Análise dos dados",
        (Language::En, MethodologyStepAnalysisDescription) => "Calculate statistical indicators and compare the performance of the two implementations across the evaluated scenes.",
        (Language::PtBr, MethodologyStepAnalysisDescription) => "Cálculo de indicadores estatísticos e comparação do desempenho das duas implementações nos cenários avaliados.",

        (Language::En, MethodologyMetricsTitle) => "Performance metrics",
        (Language::PtBr, MethodologyMetricsTitle) => "Métricas de desempenho",
        (Language::En, MethodologyMetricsDescription) => "The comparison considers both execution performance and resource consumption. Additional workload statistics are used to support the interpretation of the experimental results.",
        (Language::PtBr, MethodologyMetricsDescription) => "A comparação considera tanto o desempenho de execução quanto o consumo de recursos. Estatísticas complementares sobre a carga de trabalho são utilizadas para auxiliar na interpretação dos resultados experimentais.",
        (Language::En, MethodologyGpuTimeTitle) => "GPU execution time",
        (Language::PtBr, MethodologyGpuTimeTitle) => "Tempo de execução na GPU",

        (Language::En, MethodologyGpuTimeDescription) => "Time spent by the GPU executing the measured rendering operations, obtained through Vulkan timestamp queries.",
        (Language::PtBr, MethodologyGpuTimeDescription) => "Tempo despendido pela GPU na execução das operações de renderização medidas, obtido por meio de consultas de timestamp do Vulkan.",
        (Language::En, MethodologyFrameTimeTitle) => "Frame time",
        (Language::PtBr, MethodologyFrameTimeTitle) => "Tempo de quadro",
        (Language::En, MethodologyFrameTimeDescription) => "Time associated with the application's rendering loop, reflecting its overall frame processing performance.",
        (Language::PtBr, MethodologyFrameTimeDescription) => "Tempo associado ao laço de renderização da aplicação, refletindo o desempenho geral do processamento de quadros.",
        (Language::En, MethodologyThroughputTitle) => "Sampling throughput",
        (Language::PtBr, MethodologyThroughputTitle) => "Taxa de processamento de amostras",
        (Language::En, MethodologyThroughputDescription) => "Number of rendering samples processed per second, indicating the rate at which samples can be accumulated.",
        (Language::PtBr, MethodologyThroughputDescription) => "Quantidade de amostras de renderização processadas por segundo, indicando a taxa com que as amostras podem ser acumuladas.",
        (Language::En, MethodologyMemoryTitle) => "Graphics memory usage",
        (Language::PtBr, MethodologyMemoryTitle) => "Consumo de memória gráfica",
        (Language::En, MethodologyMemoryDescription) => "Amount of graphics memory required by each rendering implementation, according to the adopted memory measurement criteria.",
        (Language::PtBr, MethodologyMemoryDescription) => "Quantidade de memória gráfica necessária para cada implementação de renderização, conforme os critérios de medição de memória adotados.",
        (Language::En, MethodologyStatisticsTitle) => "Additional statistics",
        (Language::PtBr, MethodologyStatisticsTitle) => "Estatísticas complementares",
        (Language::En, MethodologyStatisticsDescription) => "Execution time distributions are characterized using statistical indicators such as mean, median, standard deviation and percentiles. The number of rays generated, intersections found and, when available, intersection tests performed are also considered to characterize the rendering workload.",
        (Language::PtBr, MethodologyStatisticsDescription) => "As distribuições dos tempos de execução são caracterizadas por indicadores estatísticos como média, mediana, desvio padrão e percentis. A quantidade de raios gerados, intersecções encontradas e, quando disponível, testes de intersecção realizados também são considerados para caracterizar a carga de trabalho da renderização.",


        (Language::En, Results) => "Results",
        (Language::PtBr, Results) => "Resultados",

        (Language::En, Implementation) => "Implementation",
        (Language::PtBr, Implementation) => "Implementação",

        (Language::En, About) => "About",
        (Language::PtBr, About) => "Sobre",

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
