use super::trajectory::*;
use nlhe::Wire;
use parquet::file::reader::FileReader;
use pokerkit::Arbitrary;
use std::fs::File;

#[test]
fn records_every_row_under_its_epoch() {
    let dir = std::env::temp_dir().join(format!("trajectory-{}", std::process::id()));
    let infos = (0..64).map(|_| nlhe::NlheInfo::random()).collect::<Vec<_>>();
    let edges = [kicker::Edge::Fold, kicker::Edge::Check, kicker::Edge::Call].map(nlhe::NlheEdge::from);
    let encounter = mccfr::Encounter::new(0.25, -3.5, 1.5, 9);
    Trajectory::from(dir.clone()).record(
        42,
        infos
            .iter()
            .flat_map(|info| edges.iter().map(move |edge| Wire::from((info, edge, &encounter)))),
    );
    let reader = parquet::file::reader::SerializedFileReader::new(
        File::open(dir.join("000000000042.parquet")).expect("open trajectory file"),
    )
    .expect("read trajectory file");
    assert_eq!(reader.metadata().file_metadata().num_rows(), 64 * 3);
    assert!(!dir.join("000000000042.part").exists());
    std::fs::remove_dir_all(dir).expect("clean up");
}
