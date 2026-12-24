use super::super::bridge::*;
use crate::*;

const DEAL: &str = "'d dh p1 TcQc', 'd dh p2 8s4c', 'd dh p3 9c3d', \
                    'd dh p4 Ah4h', 'd dh p5 Th5s', 'd dh p6 6c7s'";

impl Trace {
    fn record(actions: &str) -> Record {
        let text = format!(
            "variant = 'NT'\nantes = [0, 0, 0, 0, 0, 0]\n\
             blinds_or_straddles = [50, 100, 0, 0, 0, 0]\nmin_bet = 100\n\
             starting_stacks = [10000, 10000, 10000, 10000, 10000, 10000]\n\
             actions = [{DEAL}, {actions}]\n"
        );
        crate::Parse::parse(&text, "test").unwrap()
    }

    fn walked(actions: &str) -> Self {
        let record = Self::record(actions);
        Self::walk::<6>(&record, &crate::Replay::replay(&record).unwrap()).unwrap()
    }
}

#[test]
fn scale_matches_the_engines_blind() {
    assert_eq!(Trace::scale(&Trace::record("'p3 f'")).unwrap(), Amount::from(50 / pokerkit::S_BLIND));
}

#[test]
fn a_fold_around_walks_clean() {
    let trace = Trace::walked("'p3 f', 'p4 f', 'p5 f', 'p6 f', 'p1 f'");
    assert_eq!(trace.decisions(), 5);
    assert!(trace.misordered().is_empty());
    assert!(trace.illegal().is_empty());
    assert!(trace.terminated());
}

#[test]
fn a_skipped_seat_is_caught() {
    let trace = Trace::walked("'p4 f'");
    assert_eq!(trace.misordered(), [0]);
    assert!(!trace.clean());
}

#[test]
fn an_all_in_survives_the_chip_divide() {
    // 8,975 chips is a shove but divides to 179.5 engine chips; truncating
    // would leave the shover with a phantom half chip still behind.
    let trace = Trace::walked(
        "'p3 f', 'p4 f', 'p5 f', 'p6 cbr 225', 'p1 cbr 1025', 'p2 f', \
         'p6 cbr 2675', 'p1 cbr 10000', 'p6 cc', \
         'd db Kd2h7d', 'd db Js', 'd db 3s'",
    );
    assert_eq!(trace.stalled(), None);
    assert!(trace.clean());
}
