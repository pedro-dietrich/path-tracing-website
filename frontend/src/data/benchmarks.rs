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
        heatmap: "/images/cornell-aabb-test-heatmap.png",
        bvh4_size_bytes: 2_720,
        compute: ImplementationResults {
            gpu_mean_ms: 2.0783,
            samples_per_second: 997_751_300.0,
            rays_per_sample: 2.200,
        },
        ray_tracing: ImplementationResults {
            gpu_mean_ms: 1.6846,
            samples_per_second: 1_230_900_500.0,
            rays_per_sample: 1.9900003858,
        },
    },
    SceneBenchmark {
        name: "Stanford Dragon",
        heatmap: "/images/dragon-aabb-test-heatmap.png",
        bvh4_size_bytes: 66_225_792,
        compute: ImplementationResults {
            gpu_mean_ms: 4.1991,
            samples_per_second: 493_821_800.0,
            rays_per_sample: 1.256,
        },
        ray_tracing: ImplementationResults {
            gpu_mean_ms: 1.4761,
            samples_per_second: 1_404_796_000.0,
            rays_per_sample: 1.2348836902,
        },
    },
    SceneBenchmark {
        name: "Sponza Atrium",
        heatmap: "/images/sponza-aabb-test-heatmap.png",
        bvh4_size_bytes: 20_618_576,
        compute: ImplementationResults {
            gpu_mean_ms: 38.2632,
            samples_per_second: 54_193_000.0,
            rays_per_sample: 4.068,
        },
        ray_tracing: ImplementationResults {
            gpu_mean_ms: 12.3679,
            samples_per_second: 167_660_100.0,
            rays_per_sample: 3.39148030961,
        },
    },
];
