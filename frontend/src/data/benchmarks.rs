#[derive(Debug, Clone, Copy)]
pub struct ImplementationResults {
    pub gpu_mean_ms: f64,
    pub samples_per_second: f64,
    pub rays_per_sample: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct SceneBenchmark {
    pub name: &'static str,
    pub heatmap: &'static str,
    pub bvh4_size_bytes: u64,
    pub compute: ImplementationResults,
    pub ray_tracing: ImplementationResults,
}

impl SceneBenchmark {
    pub fn speedup(&self) -> f64 {
        self.compute.gpu_mean_ms / self.ray_tracing.gpu_mean_ms
    }

    pub fn time_reduction(&self) -> f64 {
        100.0 * (1.0 - self.ray_tracing.gpu_mean_ms / self.compute.gpu_mean_ms)
    }

    pub fn bvh4_size_mb(&self) -> f64 {
        self.bvh4_size_bytes as f64 / 1_000_000.0
    }
}

pub const BENCHMARKS: [SceneBenchmark; 3] = [
    SceneBenchmark {
        name: "Cornell Box",
        heatmap: "images/cornell-aabb-test-heatmap.png",
        bvh4_size_bytes: 2_720,
        compute: ImplementationResults {
            gpu_mean_ms: 1.9428,
            samples_per_second: 1_067_325.5,
            rays_per_sample: 1.9900,
        },
        ray_tracing: ImplementationResults {
            gpu_mean_ms: 1.6801,
            samples_per_second: 1_234_212.5,
            rays_per_sample: 1.9899,
        },
    },
    SceneBenchmark {
        name: "Stanford Dragon",
        heatmap: "images/dragon-aabb-test-heatmap.png",
        bvh4_size_bytes: 66_225_792,
        compute: ImplementationResults {
            gpu_mean_ms: 3.9806,
            samples_per_second: 520_926.5,
            rays_per_sample: 1.2321,
        },
        ray_tracing: ImplementationResults {
            gpu_mean_ms: 1.5093,
            samples_per_second: 1_373_881.9,
            rays_per_sample: 1.2322,
        },
    },
    SceneBenchmark {
        name: "Sponza Atrium",
        heatmap: "images/sponza-aabb-test-heatmap.png",
        bvh4_size_bytes: 20_618_576,
        compute: ImplementationResults {
            gpu_mean_ms: 34.1966,
            samples_per_second: 60_637.6,
            rays_per_sample: 3.3799,
        },
        ray_tracing: ImplementationResults {
            gpu_mean_ms: 12.3615,
            samples_per_second: 167_746.6,
            rays_per_sample: 3.3865,
        },
    },
];
