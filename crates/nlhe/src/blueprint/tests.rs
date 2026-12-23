use super::strategy::*;
use super::*;
use kicker::*;
use mccfr::*;
use monge::*;
use pokerkit::Arbitrary;
use pokerkit::*;

impl Strategy {
    fn sums(&self) -> Probability {
        self.policy().values().sum()
    }

    fn close(a: Probability, b: Probability) -> bool {
        (a - b).abs() < 1e-6
    }
}

#[test]
fn unitarity() {
    let s = Strategy::build(&[(Action::Fold, 10.0), (Action::Check, 20.0), (Action::Call(10), 30.0)]);
    assert!(Strategy::close(s.sums(), 1.0));
}

#[test]
fn epsilons() {
    let s = Strategy::build(&[(Action::Fold, 0.0), (Action::Check, 0.0), (Action::Call(10), 100.0)]);
    let p = s.policy();
    assert!(Strategy::close(s.sums(), 1.0));
    assert!(p[&Edge::from(Action::Call(10))] > 0.99);
}

#[test]
fn clamping() {
    let s = Strategy::build(&[(Action::Fold, 0.0), (Action::Check, 0.0)]);
    let p = s.policy();
    assert!(Strategy::close(s.sums(), 1.0));
    assert!(Strategy::close(p[&Edge::from(Action::Fold)], 0.5));
    assert!(Strategy::close(p[&Edge::from(Action::Check)], 0.5));
}

#[test]
fn proportionality() {
    let s = Strategy::build(&[(Action::Fold, 25.0), (Action::Check, 75.0)]);
    let p = s.policy();
    assert!(Strategy::close(p[&Edge::from(Action::Fold)], 0.25));
    assert!(Strategy::close(p[&Edge::from(Action::Check)], 0.75));
}

#[test]
fn density() {
    let s = Strategy::build(&[(Action::Fold, 10.0), (Action::Check, 30.0), (Action::Call(10), 60.0)]);
    let p = s.policy();
    for (e, v) in &p {
        assert!(Strategy::close(s.density(&NlheEdge::from(*e)), *v));
    }
}

#[test]
fn unsupported() {
    let s = Strategy::build(&[(Action::Fold, 50.0), (Action::Check, 50.0)]);
    assert_eq!(s.density(&NlheEdge::from(Action::Call(10))), 0.0);
}

#[test]
fn construction() {
    let i = NlheInfo::random();
    let d: Vec<Decision<NlheEdge>> = i
        .choices()
        .into_iter()
        .map(NlheEdge::from)
        .enumerate()
        .map(|(idx, edge)| Decision::new(edge, (idx + 1).to_f32() * 10.0, idx as u32, 0.0))
        .collect();
    let expected = d.len();
    let s = Strategy::from((i, d));
    assert_eq!(s.info(), &i);
    assert_eq!(s.accumulated().len(), expected);
    assert_eq!(s.visits().len(), expected);
    assert!(Strategy::close(s.sums(), 1.0));
}

#[test]
fn singularity() {
    let s = Strategy::build(&[(Action::Fold, 42.0)]);
    assert!(Strategy::close(s.policy()[&Edge::from(Action::Fold)], 1.0));
}

#[test]
fn support() {
    let s = Strategy::build(&[(Action::Fold, 1.0), (Action::Check, 1.0), (Action::Call(10), 1.0)]);
    assert_eq!(s.support().count(), 3);
}

#[test]
fn positivity() {
    let s = Strategy::build(&[(Action::Fold, 5.0), (Action::Check, 15.0), (Action::Call(10), 80.0)]);
    for &p in s.policy().values() {
        assert!(p > 0.0 && p <= 1.0);
    }
}
