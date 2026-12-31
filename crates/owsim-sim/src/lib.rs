pub mod calibration;
pub mod compiled;
pub mod engine;
pub mod error;
pub mod rng;

pub use calibration::{
    BucketCalibration, CalibrationBundle, calibrate_all_buckets, calibrate_bucket,
};
pub use compiled::{CompiledEngine, CompiledHero, CompiledMap, CompiledPerk, CompiledTeam};
pub use engine::{
    AttributionBreakdown, BenchmarkResult, MatchupConfig, SimulationTelemetry, TeamOutputProfile,
    compute_attribution, detect_team_profile, run_throughput_benchmark, simulate_matchup,
    wilson_ci_95,
};
pub use error::SimError;
pub use rng::WyRand;
