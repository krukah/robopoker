/// Lifecycle phase of a live hand. Derived from `LiveGame` state — never
/// stored, never set explicitly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Waiting,
    Playing,
    Showdown,
    Settled,
}
