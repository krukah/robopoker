use super::schema::*;
use super::*;
use kicker::Recall;

impl Schema {
    fn path() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bin/litmus/scenarios.json")
    }
}

/// Parse the checked-in catalog. Catches schema drift and JSON typos
/// without needing a database connection.
#[test]
fn scenarios_json_parses() {
    let scenarios = Schema::load(&Schema::path()).expect("scenarios.json must parse");
    assert!(!scenarios.hands().is_empty());
    assert!(!scenarios.histories().is_empty());
    assert!(!scenarios.categories().is_empty());
}

/// Build a witness against every history that declares `expected_spr` and confirm the
/// runner's bucket validator agrees.
#[test]
fn expected_spr_declarations_match_geometry() {
    let scenarios = Schema::load(&Schema::path()).unwrap();
    let catalog = Catalog::new(&scenarios);
    let n = scenarios
        .histories()
        .iter()
        .flat_map(|(street, hs)| hs.iter().map(move |(name, def)| (street, name, def)))
        .filter(|(_, _, def)| def.expected_spr().is_some())
        .map(|(street, name, _)| {
            let dotted = format!("{street}.{name}");
            Catalog::build_witness(&catalog, "AKo", &dotted).unwrap_or_else(|e| panic!("SPR history `{dotted}`: {e}"));
        })
        .count();
    assert!(n > 0, "expected at least one history with expected_spr");
}

/// Every composed case's edge parses and every state it reads builds a witness, so a bad
/// action, board or reference fails here rather than as an ERROR row in a report.
#[test]
fn every_case_builds_its_witnesses() {
    let scenarios = Schema::load(&Schema::path()).unwrap();
    let catalog = Catalog::new(&scenarios);
    let cases = Compose::resolve(&scenarios).expect("families must expand");
    cases
        .iter()
        .inspect(|case| {
            Catalog::parse_edge(case.edge()).unwrap_or_else(|e| panic!("`{}`: {e}", case.name()));
        })
        .filter(|case| !matches!(case.kind(), TestKind::Range | TestKind::Usage))
        .for_each(|case| {
            let states = match (case.hand(), case.hands(), case.histories()) {
                (Some(hand), _, Some(lines)) => lines.iter().map(|l| (hand.to_string(), l.clone())).collect(),
                (_, Some(hands), _) => hands.iter().map(|h| (h.clone(), case.history().to_string())).collect(),
                (Some(hand), None, None) => {
                    vec![(hand.to_string(), case.history().to_string())]
                }
                _ => vec![],
            };
            assert!(!states.is_empty(), "`{}` reads no hand", case.name());
            states.iter().for_each(|(hand, history)| {
                Catalog::build_witness(&catalog, hand, history)
                    .unwrap_or_else(|e| panic!("`{}` at {hand} / {history}: {e}", case.name()));
            });
        });
}

/// Every prefix of every history assembles to a decision, with only the streets its actions
/// reached dealt, and the whole line ends on the point of view's own decision.
#[test]
fn every_prefix_of_every_history_assembles() {
    let scenarios = Schema::load(&Schema::path()).unwrap();
    let catalog = Catalog::new(&scenarios);
    scenarios
        .histories()
        .iter()
        .flat_map(|(street, hs)| hs.keys().map(move |name| format!("{street}.{name}")))
        .for_each(|dotted| {
            let cards = Catalog::combos(&catalog, &dotted).unwrap().remove(0);
            let len = Catalog::actions(&catalog, &dotted).unwrap().len();
            (0..=len).for_each(|n| {
                let w = Catalog::assemble(&catalog, &cards, &dotted, n)
                    .unwrap_or_else(|e| panic!("`{dotted}` after {n} actions: {e}"));
                assert!(w.head().turn() != kicker::Turn::Chance, "`{dotted}` after {n} actions sits at a deal");
                assert!(n < len || w.can_play(), "`{dotted}` does not end on its point of view's decision");
            });
        });
}

/// A range case names a history whose board leaves combos to weigh, and a usage case
/// names a postflop street, the only ones grid usage counts bet sizes on.
#[test]
fn range_and_usage_cases_are_complete() {
    let scenarios = Schema::load(&Schema::path()).unwrap();
    let catalog = Catalog::new(&scenarios);
    let cases = Compose::resolve(&scenarios).expect("families must expand");
    let ranges = cases
        .iter()
        .filter(|case| case.kind() == TestKind::Range)
        .inspect(|case| {
            let combos = Catalog::combos(&catalog, case.history()).unwrap_or_else(|e| panic!("`{}`: {e}", case.name()));
            let first = combos.first().unwrap_or_else(|| panic!("`{}`: no combos", case.name()));
            let len = Catalog::actions(&catalog, case.history()).unwrap().len();
            Catalog::assemble(&catalog, first, case.history(), len)
                .unwrap_or_else(|e| panic!("`{}`: {e}", case.name()));
        })
        .count();
    let usages = cases
        .iter()
        .filter(|case| case.kind() == TestKind::Usage)
        .inspect(|case| {
            assert!(
                matches!(case.street(), Some("flop" | "turn" | "river")),
                "`{}` needs a postflop street",
                case.name()
            );
        })
        .count();
    assert!(ranges > 0 && usages > 0);
}
