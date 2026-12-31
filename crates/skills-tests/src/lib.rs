#![cfg(test)]

#[path = "../../skills/src/main.rs"]
mod app;

use app::policy::{decide, rows};
use app::render::render;

const TEMPLATE: &[u8] = include_bytes!("../../../examples/review/SKILL.in.md");
const GOLDEN: &[u8] = include_bytes!("../../../examples/review/SKILL.md");
const CAPS: [u8; 4] = [2, 2, 1, 0];
const SLOT: &str = "<!-- chrono-skills -->";
const LIMIT: usize = 65_536;

#[test]
fn all_decisions_and_single_invalid_fields() {
    // Rows are (cap, request). The three groups of columns are denied, missing,
    // authorized. Each group lists (available, empty) as FF, FT, TF, TT.
    #[rustfmt::skip]
    let expected: [[u8; 12]; 9] = [
        [0,0,0,0, 0,0,0,0, 0,0,0,0],
        [0,0,0,0, 0,0,0,0, 0,0,0,0],
        [0,0,0,0, 0,0,0,0, 0,0,0,0],
        [0,0,0,0, 0,0,0,0, 0,0,0,0],
        [0,0,0,0, 1,1,1,1, 1,1,2,4],
        [0,0,0,0, 1,1,1,1, 1,1,2,4],
        [0,0,0,0, 0,0,0,0, 0,0,0,0],
        [0,0,0,0, 1,1,1,1, 1,1,2,4],
        [0,0,0,0, 1,1,1,1, 1,1,3,5],
    ];
    let mut counts = [0; 6];
    let mut invalid = 0;
    let mut mismatches = Vec::new();
    for (index, row) in expected.iter().enumerate() {
        let cap = (index / 3) as u8;
        let request = (index % 3) as u8;
        for (column, &want) in row.iter().enumerate() {
            let grant = (column / 4) as u8;
            let available = column % 4 >= 2;
            let empty = column % 2 == 1;
            let got = decide(cap, request, grant, available, empty);
            if got == want {
                counts[got as usize] += 1;
            } else {
                mismatches.push(((cap, request, grant, available, empty), want, got));
            }
        }
    }
    for bad in 3..=u8::MAX {
        for a in 0..=2 {
            for b in 0..=2 {
                for (cap, request, grant) in [(bad, a, b), (a, bad, b), (a, b, bad)] {
                    for available in [false, true] {
                        for empty in [false, true] {
                            assert_eq!(
                                decide(cap, request, grant, available, empty),
                                0,
                                "cap={cap} request={request} grant={grant} available={available} empty={empty}"
                            );
                            invalid += 1;
                        }
                    }
                }
            }
        }
    }
    println!(
        "decision matches {counts:?}, invalid inputs skipped {invalid}, mismatches {}",
        mismatches.len()
    );
    assert!(
        mismatches.is_empty(),
        "(input, expected, actual) {mismatches:?}"
    );
    assert_eq!(counts, [76, 24, 3, 1, 3, 1]);
    assert_eq!(invalid, 27_324);
}

#[test]
fn every_policy_and_its_only_permitted_changes() {
    let decisions = [
        "Skip | Skip | Skip | Skip | Skip | Skip",
        "Skip | Defer | Run once | Finish | Run once | Finish",
        "Skip | Defer | Run once | Finish | Continue | Rotate",
    ];
    let header = "| Operation | Unrequested or denied | Missing authority or unavailable | Once | Once, empty | Ongoing | Ongoing, empty |\n|---|---|---|---|---|---|---|";
    let (before, after) = std::str::from_utf8(TEMPLATE)
        .unwrap()
        .split_once(SLOT)
        .unwrap();
    let mut mismatches = Vec::new();
    for n in 0..81 {
        let caps = [n / 27, n / 9 % 3, n / 3 % 3, n % 3];
        let mut expected = header.to_owned();
        for (i, &cap) in caps.iter().enumerate() {
            expected.push_str(&format!("\n| {} | {} |", i + 1, decisions[cap as usize]));
        }
        let table = rows(&caps);
        if table.as_deref() != Some(expected.as_bytes()) {
            mismatches.push((caps, "rows"));
        } else if render(TEMPLATE, table.as_deref().unwrap()).as_deref()
            != Some(format!("{before}{expected}{after}").as_bytes())
        {
            mismatches.push((caps, "render"));
        }
    }
    println!(
        "81 policies and complete documents, mismatches {}",
        mismatches.len()
    );
    assert!(
        mismatches.is_empty(),
        "(caps, first mismatch) {mismatches:?}"
    );
}

#[test]
fn repeated_generation_matches_the_full_installed_example() {
    for _ in 0..2 {
        let table = rows(&CAPS).unwrap();
        let actual = render(TEMPLATE, &table).unwrap();
        assert_eq!(actual, GOLDEN);
    }
    let table = rows(&[2, 1, 1, 0]).unwrap();
    let expected = std::str::from_utf8(GOLDEN).unwrap().replace(
        "| 2 | Skip | Defer | Run once | Finish | Continue | Rotate |",
        "| 2 | Skip | Defer | Run once | Finish | Run once | Finish |",
    );
    assert_ne!(expected.as_bytes(), GOLDEN);
    assert_eq!(render(TEMPLATE, &table).unwrap(), expected.as_bytes());
}

#[test]
fn policy_accepts_only_four_raw_caps() {
    for bad in [
        &[][..],
        &[2],
        &[2, 2],
        &[2, 2, 1],
        &[2, 2, 1, 0, 0],
        b"2210",
    ] {
        assert_eq!(rows(bad), None, "policy {bad:?}");
    }
    for i in 0..CAPS.len() {
        for bad in 3..=u8::MAX {
            let mut caps = CAPS;
            caps[i] = bad;
            assert_eq!(rows(&caps), None, "policy {caps:?}");
        }
    }
}

#[test]
fn render_preserves_mixed_line_endings_and_unicode() {
    for open in ["\n", "\r\n"] {
        for close in ["\n", "\r\n"] {
            for tail in ["", "\n", "\r\n", "\n尾声", "\r\n尾声\n"] {
                let prefix = format!("---{open}name: résumé\n---{close}🔎\n");
                let source = format!("{prefix}{SLOT}{tail}");
                let expected = format!("{prefix}a\nβ{tail}");
                assert_eq!(
                    render(source.as_bytes(), "a\nβ".as_bytes()).unwrap(),
                    expected.as_bytes()
                );
            }
        }
    }
}

#[test]
fn malformed_front_matter_and_ambiguous_slots_are_rejected() {
    for source in [
        "",
        "<!-- chrono-skills -->",
        " ---\n---\n<!-- chrono-skills -->",
        "--- \n---\n<!-- chrono-skills -->",
        "---\nname: x\n<!-- chrono-skills -->",
        "---\nname: ---\n<!-- chrono-skills -->",
        "---\n ---\n<!-- chrono-skills -->",
        "---\n--- \n<!-- chrono-skills -->",
        "---\n---\r<!-- chrono-skills -->",
        "---\n<!-- chrono-skills -->\n---\n",
        "---\n---\n",
        "---\n---\n<!-- chrono-Skills -->",
        "---\n---\n <!-- chrono-skills -->",
        "---\n---\n<!-- chrono-skills --> ",
        "---\n---\n<!-- chrono-skills -->\r",
        "---\n---\nx<!-- chrono-skills -->",
        "---\n---\n<!-- chrono-skills -->x",
        "---\n---\n<!-- chrono-skills -->\n<!-- chrono-skills -->",
        "---\nname: <!-- chrono-skills -->\n---\n<!-- chrono-skills -->",
        "---\n---\n<!-- chrono-skills -->\ntext <!-- chrono-skills -->!",
    ] {
        assert_eq!(render(source.as_bytes(), b"x"), None, "source {source:?}");
    }
}

#[test]
fn source_and_replacement_have_independent_byte_limits() {
    let prefix = "---\n---\n";
    let small = format!("{prefix}{SLOT}");
    assert_eq!(render(small.as_bytes(), b"x").unwrap(), b"---\n---\nx");
    assert_eq!(render(small.as_bytes(), b""), None);
    let mut large = small + "\n";
    large.push_str(&"a".repeat(LIMIT - large.len()));
    let max_rows = vec![b'r'; LIMIT];
    let expected = [
        &large.as_bytes()[..prefix.len()],
        &max_rows,
        &large.as_bytes()[prefix.len() + SLOT.len()..],
    ]
    .concat();
    assert_eq!(render(large.as_bytes(), &max_rows).unwrap(), expected);
    large.push('x');
    assert_eq!(render(large.as_bytes(), b"x"), None);
    assert_eq!(render(TEMPLATE, &vec![b'r'; LIMIT + 1]), None);
}
