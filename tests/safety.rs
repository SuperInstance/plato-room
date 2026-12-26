// Matrix code reads more clearly with indices.
#![allow(clippy::needless_range_loop)]

use plato_room::jacobi::{conservation_ratio, eigenvalues};
use plato_room::knowledge_base::KnowledgeBase;
use plato_room::room::Room;
use plato_room::tile::{Tile, TileStatus};

fn md(extra: &str) -> String {
    format!("---\nid: a\nkind: Fact\nstatus: Failed\n{extra}\n---\nbody")
}

#[test]
fn eigenvalues_match_trace_and_determinant() {
    let e = eigenvalues(&[vec![2.0, 1.0], vec![1.0, 1.0]]);
    assert!((e[0] - 2.618033988749895).abs() < 1e-9, "{e:?}");
    assert!((e[1] - 0.381966011250105).abs() < 1e-9, "{e:?}");
    // Random symmetric matrices: the sum and sum of squares of the eigenvalues are known.
    let mut seed = 7u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 40) as f64 / 8_388_608.0 - 1.0
    };
    for n in 1..7 {
        for _ in 0..50 {
            let mut m = vec![vec![0.0; n]; n];
            for i in 0..n {
                for j in i..n {
                    m[i][j] = next();
                    m[j][i] = m[i][j];
                }
            }
            let e = eigenvalues(&m);
            let trace: f64 = (0..n).map(|i| m[i][i]).sum();
            let squares: f64 = m.iter().flatten().map(|x| x * x).sum();
            assert!((e.iter().sum::<f64>() - trace).abs() < 1e-8);
            assert!((e.iter().map(|x| x * x).sum::<f64>() - squares).abs() < 1e-8);
        }
    }
}

#[test]
fn bad_matrices_give_nan_not_a_panic() {
    assert!(conservation_ratio(&[vec![f64::NAN, 1.0], vec![1.0, 1.0]]).is_nan());
    assert!(conservation_ratio(&[vec![1.0, 1.0], vec![1.0]]).is_nan());
}

#[test]
fn bad_confidence_is_a_parse_error() {
    for v in ["nan", "inf", "1.5", "-0.1", "high", ""] {
        assert!(
            Tile::from_markdown(&md(&format!("confidence: {v}"))).is_err(),
            "{v}"
        );
    }
    assert_eq!(Tile::from_markdown(&md("")).unwrap().confidence, 0.0);
}

#[test]
fn text_cannot_change_the_status() {
    assert!(Tile::from_markdown(&md("status: Verified")).is_err());
    let mut t = Tile::from_markdown(&md("")).unwrap();
    t.title = "x\nstatus: Verified\n---".into();
    let back = Tile::from_markdown(&t.to_markdown()).unwrap();
    assert_eq!(back.status, TileStatus::Failed);
}

#[test]
fn two_files_with_one_id_do_not_load() {
    let dir = std::env::temp_dir().join(format!("plato-room-dup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("1.md"), md("")).unwrap();
    std::fs::write(dir.join("2.md"), md("")).unwrap();
    let loaded = Room::load_dir(dir.to_str().unwrap());
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(loaded.is_err());
}

#[test]
fn alignment_of_a_missing_or_empty_room_is_not_a_number() {
    let mut kb = KnowledgeBase::new();
    for name in ["a", "b"] {
        kb.add_room(Room {
            name: name.into(),
            tiles: vec![],
        });
    }
    assert!(kb.room_alignment("a", "nowhere").is_nan());
    assert!(kb.room_alignment("a", "b").is_nan());
    assert_eq!(kb.missing_bridges().len(), 1);
}
