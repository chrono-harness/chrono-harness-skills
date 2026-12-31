#![cfg(test)]

#[path = "../../skills/src/main.rs"]
mod app;

#[test]
fn version_probe_takes_no_project_or_extra_operands() {
    assert!(app::version_request(b"--version", true));
    assert!(!app::version_request(b"--version", false));
    assert!(!app::version_request(b"version", true));
    assert_eq!(app::io::entry(["--version".into()].into_iter()), 0);
    assert_eq!(
        app::io::entry(["--version".into(), ".".into()].into_iter()),
        2
    );
    assert_eq!(
        app::io::entry(["--version".into(), ".".into(), "x".into()].into_iter()),
        2
    );
}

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

use app::{accepted, challenge, execute, io, mode, receipt, status, Report};
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::Path;

const POLICY: &[u8] = include_bytes!("../../../examples/review/policy.rs");
const SUCCESS: &[u8] = b"\n# env-dep:VERUSDOC\nverification results:: 2 verified, 0 errors\n";

#[test]
fn check_only_compares_and_only_proved_changes_publish() {
    assert_eq!(mode(b"check"), Some(false));
    assert_eq!(mode(b"generate"), Some(true));
    assert_eq!(mode(b"Generate"), None);
    assert_eq!(mode(b"check\0"), None);
    for (report, exit, message) in [
        (Report::Updated, 0, "generated SKILL.md"),
        (Report::Clean, 0, "up to date"),
        (Report::Drift, 1, "SKILL.md differs or is absent"),
        (Report::Invalid, 2, "invalid policy or template"),
        (Report::Unproved, 2, "policy verification failed"),
        (Report::WriteFailed, 2, "could not replace SKILL.md"),
    ] {
        assert_eq!(status(report), (exit, message));
    }
    let mut changed = GOLDEN.to_vec();
    changed[0] ^= 1;
    for current in [None, Some(GOLDEN), Some(changed.as_slice())] {
        for write in [false, true] {
            for proven in [false, true] {
                for writable in [false, true] {
                    let mut calls = Vec::new();
                    let report = execute(
                        write,
                        POLICY,
                        TEMPLATE,
                        current,
                        |_| proven,
                        |data| {
                            calls.push(data.to_vec());
                            writable
                        },
                    );
                    let expected = if !proven {
                        Report::Unproved
                    } else if current == Some(GOLDEN) {
                        Report::Clean
                    } else if !write {
                        Report::Drift
                    } else if writable {
                        Report::Updated
                    } else {
                        Report::WriteFailed
                    };
                    assert_eq!(report, expected);
                    if matches!(expected, Report::Updated | Report::WriteFailed) {
                        assert_eq!(calls, [GOLDEN]);
                    } else {
                        assert!(calls.is_empty());
                    }
                }
            }
        }
    }
    for (p, t) in [(b"" as &[u8], TEMPLATE), (POLICY, b"" as &[u8])] {
        assert_eq!(
            execute(true, p, t, None, |_| panic!(), |_| panic!()),
            Report::Invalid
        );
    }
}

#[test]
fn proof_input_covers_exact_claims_and_source() {
    for line in [
        "// limits: 2210",
        "// limits: 22100\n",
        "// limits: 2213\n",
        "// LIMITS: 2210\n",
        "// limits: -210\n",
        "// limits: 1210\r",
    ] {
        assert!(challenge(line.as_bytes()).is_none());
    }
    let mut big = POLICY.to_vec();
    big.resize(65536, b' ');
    assert!(challenge(&big).is_some());
    big.push(b' ');
    assert!(challenge(&big).is_none());
    for n in 0..81 {
        let values = [n / 27, n / 9 % 3, n / 3 % 3, n % 3];
        let [a, b, c, d] = values;
        let input = format!("// limits: {a}{b}{c}{d}\r\n// example");
        let (code, caps) = challenge(input.as_bytes()).unwrap();
        assert_eq!(caps, values);
        let expected=format!("vstd::prelude::verus! {{ fn check_limits() {{ let a=limit(1); assert(a=={a}); let b=limit(2); assert(b=={b}); let c=limit(3); assert(c=={c}); let d=limit(4); assert(d=={d}); }} }}\n{input}");
        assert_eq!(code, expected.as_bytes());
    }
    for count in ["", "0", "1", "01", "-2", "2 errors", "2", "25"] {
        let raw =
            format!("\n# env-dep:VERUSDOC\nverification results:: {count} verified, 0 errors\n");
        assert_eq!(receipt(raw.as_bytes()), matches!(count, "2" | "25"));
    }
    assert!(!receipt(&SUCCESS[1..]));
    assert!(!receipt(&SUCCESS[..SUCCESS.len() - 1]));
    assert!(!receipt(b""));
    for bits in 0..8 {
        assert_eq!(
            accepted(bits & 1 > 0, bits & 2 > 0, bits & 4 > 0),
            bits == 7
        );
    }
}

fn mock_compiler(
    program: &str,
    args: &[&str],
    input: &[u8],
) -> std::io::Result<(bool, bool, Vec<u8>)> {
    assert_eq!(program, "verus");
    assert_eq!(
        args,
        [
            "--no-cheating",
            "--no-external-by-default",
            "--crate-type=lib",
            "--compile",
            "--emit=dep-info",
            "-o",
            "-",
            "-"
        ]
    );
    assert_eq!(input, challenge(POLICY).unwrap().0);
    Ok((true, true, SUCCESS.to_vec()))
}

#[test]
fn failed_boundaries_keep_last_good_file_and_unrelated_bytes() {
    let root = std::env::current_exe()
        .unwrap()
        .with_extension(format!("scratch-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let policy = root.join("policy.rs");
    let source = root.join("SKILL.in.md");
    let output = root.join("SKILL.md");
    let unrelated = root.join("AGENTS.md");
    fs::write(&unrelated, b"unrelated").unwrap();
    let never = |_: &Path, _: &[u8]| -> std::io::Result<()> { panic!("unexpected publication") };
    assert_eq!(
        io::run(true, &root, mock_compiler, never)
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
    fs::write(&policy, POLICY).unwrap();
    fs::write(&source, [0xff]).unwrap();
    assert!(io::run(true, &root, mock_compiler, never).is_err());
    fs::write(&source, TEMPLATE).unwrap();
    assert_eq!(
        io::run(false, &root, mock_compiler, never).unwrap(),
        Report::Drift
    );
    assert!(!output.exists());
    fs::write(&output, b"last good").unwrap();
    for reply in [
        (false, false, SUCCESS.to_vec()),
        (true, true, vec![]),
        (true, false, SUCCESS.to_vec()),
    ] {
        assert_eq!(
            io::run(true, &root, |_, _, _| Ok(reply), never).unwrap(),
            Report::Unproved
        );
    }
    for kind in [
        ErrorKind::NotFound,
        ErrorKind::BrokenPipe,
        ErrorKind::TimedOut,
    ] {
        assert_eq!(
            io::run(true, &root, |_, _, _| Err(Error::from(kind)), never)
                .unwrap_err()
                .kind(),
            kind
        );
    }
    for kind in [ErrorKind::PermissionDenied, ErrorKind::Interrupted] {
        assert_eq!(
            io::run(true, &root, mock_compiler, |_, _| Err(Error::from(kind)))
                .unwrap_err()
                .kind(),
            kind
        );
    }
    let temp = root.join(format!(".SKILL.md.{}.tmp", std::process::id()));
    fs::write(&temp, b"someone else's output").unwrap();
    assert_eq!(
        io::run(true, &root, mock_compiler, io::replace)
            .unwrap_err()
            .kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read(&temp).unwrap(), b"someone else's output");
    fs::remove_file(&temp).unwrap();
    assert_eq!(fs::read(&output).unwrap(), b"last good");
    assert_eq!(
        io::run(true, &root, mock_compiler, io::replace).unwrap(),
        Report::Updated
    );
    assert_eq!(fs::read(&output).unwrap(), GOLDEN);
    assert_eq!(
        io::run(true, &root, mock_compiler, never).unwrap(),
        Report::Clean
    );
    assert_eq!(
        io::run(false, &root, mock_compiler, never).unwrap(),
        Report::Clean
    );
    fs::remove_file(&output).unwrap();
    std::os::unix::fs::symlink(&unrelated, &output).unwrap();
    assert!(io::run(true, &root, mock_compiler, never).is_err());
    assert_eq!(fs::read(&unrelated).unwrap(), b"unrelated");
    for file in [policy, source, output, unrelated] {
        fs::remove_file(file).unwrap();
    }
    fs::remove_dir(&root).unwrap();
}
