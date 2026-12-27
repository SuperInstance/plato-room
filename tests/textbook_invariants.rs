//! Invariants stated in the README, pinned.
use plato_room::jacobi::{conservation_ratio, eigenvalues};
use plato_room::room::Room;
use plato_room::tile::Tile;

fn tile(id: &str, conf: f64, deps: &str) -> Tile {
    Tile::from_markdown(&format!(
        "---\nid: {id}\nkind: Fact\nstatus: Verified\nconfidence: {conf}\ndependencies: {deps}\n---\nbody\n"
    )).unwrap()
}

#[test]
fn conservation_ratio_worked_numbers() {
    // One tile: CR = 1. Two independent: 0.9/1.5 = 0.6.
    let mut r = Room {
        name: "t".into(),
        tiles: vec![tile("a", 0.9, "")],
    };
    assert!((r.conservation() - 1.0).abs() < 1e-12);
    r.insert(tile("b", 0.6, ""));
    assert!((r.conservation() - 0.6).abs() < 1e-12);
    // Dependent pair: A=[[0.9,0.75],[0.75,0.6]], CR = 1.5149/1.5 > 1.
    let mut r2 = Room {
        name: "t".into(),
        tiles: vec![tile("a", 0.9, "")],
    };
    r2.insert(tile("b", 0.6, "a"));
    assert!((r2.conservation() - 1.0099).abs() < 1e-3);
    assert!(r2.conservation() > 1.0);
    assert_eq!(
        Room {
            name: String::new(),
            tiles: vec![]
        }
        .conservation(),
        0.0
    );
}

#[test]
fn eigenvalues_preserve_trace_and_known_spectra() {
    let e = eigenvalues(&[vec![0.9, 0.75], vec![0.75, 0.6]]);
    assert!((e.iter().sum::<f64>() - 1.5).abs() < 1e-12);
    assert!((e[0] - 1.51485).abs() < 1e-4);
    assert!(e[1] < 0.0);
    let d = eigenvalues(&[vec![3.0, 0.0], vec![0.0, -1.0]]);
    assert!((d[0] - 3.0).abs() < 1e-12 && (d[1] + 1.0).abs() < 1e-12);
    assert!(eigenvalues(&[vec![1.0, 2.0]])[0].is_nan()); // non-square
    assert_eq!(conservation_ratio(&[]), 0.0);
}

#[test]
fn parser_contract_and_round_trip() {
    assert!(Tile::from_markdown(
        "---\nid: x\nkind: Fact\nstatus: Verified\nconfidence: 1.5\n---\nb"
    )
    .is_err());
    assert!(
        Tile::from_markdown("---\nid: x\nid: y\nkind: Fact\nstatus: Verified\n---\nb").is_err()
    );
    assert!(
        Tile::from_markdown("---\nid: x\nkind: Fact\nstatus: Verified\n---\nb")
            .unwrap()
            .confidence
            == 0.0
    );
    let t = tile("a", 0.9, "b, c");
    let back = Tile::from_markdown(&t.to_markdown()).unwrap();
    assert_eq!(back.id, "a");
    assert_eq!(back.dependencies, vec!["b".to_string(), "c".to_string()]);
    assert!((back.confidence - 0.9).abs() < 1e-12);
}

#[test]
fn suggest_next_priority_failures_frontier_gaps() {
    let mut r = Room {
        name: "t".into(),
        tiles: vec![tile("a", 0.5, "missing")],
    };
    assert_eq!(r.suggest_next().as_deref(), Some("missing"));
    r.insert(
        Tile::from_markdown("---\nid: f\nkind: Failure\nstatus: Failed\nconfidence: 0.1\n---\nx")
            .unwrap(),
    );
    assert_eq!(r.suggest_next().as_deref(), Some("f"));
}
