use neural::*;

/// [`DeepHyperParams`] as the page sends them, as JSON.
#[derive(serde::Deserialize)]
pub struct Knobs {
    traversals: usize,
    capacity: usize,
    width: usize,
    depth: usize,
    steps: usize,
    batch: usize,
    rate: f64,
    #[serde(default)]
    warm: bool,
}

impl From<Knobs> for DeepHyperParams {
    fn from(knobs: Knobs) -> Self {
        let Knobs {
            traversals,
            capacity,
            width,
            depth,
            steps,
            batch,
            rate,
            warm,
        } = knobs;
        Self::new(traversals, capacity, width, depth, steps, batch, rate).with_warm(warm)
    }
}
