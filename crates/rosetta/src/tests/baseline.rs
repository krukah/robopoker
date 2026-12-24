use crate::*;
use deuce::*;
use kicker::*;
use pokerkit::*;

impl Baseline {
    fn profile(index: usize, share: Probability, board: &str) -> Profile {
        Profile::from((
            Census::from((Abstraction::from((Street::Flop, index)), 100, share, 0.5, 0.1)),
            ["AsKh", "QsJh", "9s8h"]
                .iter()
                .map(|hole| format!("{hole} ~ {board}"))
                .map(|obs| Observation::try_from(obs.as_str()).expect("parses"))
                .collect::<Vec<Observation>>(),
        ))
    }
}

/// Half the street is monotone, so being monotone is worth +50 points to
/// the bucket that always is and -50 to the one that never is.
#[test]
fn lift_is_a_bucket_against_its_street() {
    let street = vec![
        Baseline::profile(0, 0.5, "2d 7d 5d"),
        Baseline::profile(1, 0.5, "2d 7c 5s"),
    ];
    let baseline = Baseline::from(street.as_slice());
    assert!((baseline.frequency(Feature::MonotoneBoard) - 0.5).abs() < 1e-6);
    assert!((baseline.lift(Feature::MonotoneBoard, 1.0) - 0.5).abs() < 1e-6);
    assert!((baseline.lift(Feature::MonotoneBoard, 0.0) + 0.5).abs() < 1e-6);
}

/// Both buckets are 100% low-board; only one is monotone. Frequency alone
/// cannot tell them apart, which is the whole reason lift exists.
#[test]
fn distinguishes_prefers_the_surprising_over_the_universal() {
    let street = vec![
        Baseline::profile(0, 0.5, "2d 7d 5d"),
        Baseline::profile(1, 0.5, "2d 7c 5s"),
    ];
    let baseline = Baseline::from(street.as_slice());
    assert_eq!(
        Some(Feature::MonotoneBoard),
        baseline
            .distinguishes(&street[0], &Feature::BOARD, 0.5)
            .map(|(feature, _)| feature)
    );
    assert!(baseline.frequency(Feature::LowBoard) > baseline.frequency(Feature::MonotoneBoard));
}
