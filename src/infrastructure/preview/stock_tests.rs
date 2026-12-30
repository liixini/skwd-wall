use super::*;

#[test]
fn cached_analysis_recovers() {
    let directory = tempfile::tempdir().unwrap();
    let (from, to) = stock_pair(directory.path().to_str().unwrap()).unwrap();
    let from = Path::new(&from);
    let to = Path::new(&to);
    let pair = analysis(from, to).unwrap();
    let (outgoing, _) = pair.load(from, to, paper_control::SourceCheck::Content).unwrap();
    let maps = &outgoing.unwrap().1;
    std::fs::write(maps, b"broken").unwrap();
    assert!(paper_control::PreparedMaps::open(maps).is_err());
    std::fs::write(from, b"broken").unwrap();
    let pair = analysis(from, to).unwrap();
    pair.load(from, to, paper_control::SourceCheck::Content).unwrap();
    assert_eq!(std::fs::read(from).unwrap(), STOCK_A.1);
    assert_eq!(std::fs::read(maps).unwrap(), TORI.maps);
    assert!(paper_control::PreparedMaps::open(maps).is_ok());
}
