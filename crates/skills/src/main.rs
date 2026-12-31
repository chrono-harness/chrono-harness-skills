#![cfg_attr(verus_keep_ghost, feature(proc_macro_hygiene))]
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

pub mod policy;
pub mod render;

#[cfg(verus_keep_ghost)]
verus! {
pub open spec fn claims(p: Seq<u8>) -> bool {
    &&& 16 <= p.len() <= 65536
    &&& p.take(11) == b"// limits: "@
    &&& 48 <= p[11] <= 50 && 48 <= p[12] <= 50 && 48 <= p[13] <= 50 && 48 <= p[14] <= 50
    &&& p[15] == 10 || (p.len() > 16 && p[15] == 13 && p[16] == 10)
}

pub open spec fn caps(p: Seq<u8>) -> Seq<u8> {
    seq![(p[11]-48) as u8, (p[12]-48) as u8, (p[13]-48) as u8, (p[14]-48) as u8]
}

pub open spec fn obligations(p: Seq<u8>) -> Seq<u8> {
    b"vstd::prelude::verus! { fn check_limits() { let a=limit(1); assert(a=="@
    + seq![p[11]] + b"); let b=limit(2); assert(b=="@
    + seq![p[12]] + b"); let c=limit(3); assert(c=="@
    + seq![p[13]] + b"); let d=limit(4); assert(d=="@
    + seq![p[14]] + b"); } }\n"@ + p
}
}

#[cfg_attr(verus_keep_ghost, verus_spec(r =>
    ensures r.is_some() == claims(p@),
        r.is_some() ==> r.unwrap().0@ == obligations(p@)
            && r.unwrap().1@ == caps(p@) && policy::legal(r.unwrap().1@)
))]
pub fn challenge(p: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    if p.len() < 16
        || p.len() > 65536
        || !p.starts_with(b"// limits: ")
        || p[15] != 10 && !(p.len() > 16 && p[15] == 13 && p[16] == 10)
        || p[11] < 48
        || p[11] > 50
        || p[12] < 48
        || p[12] > 50
        || p[13] < 48
        || p[13] > 50
        || p[14] < 48
        || p[14] > 50
    {
        return None;
    }
    #[cfg(verus_keep_ghost)]
    vstd::prelude::proof! { assert(p@.take(11) == b"// limits: "@); }
    let mut code = Vec::new();
    code.extend_from_slice(
        b"vstd::prelude::verus! { fn check_limits() { let a=limit(1); assert(a==",
    );
    code.push(p[11]);
    code.extend_from_slice(b"); let b=limit(2); assert(b==");
    code.push(p[12]);
    code.extend_from_slice(b"); let c=limit(3); assert(c==");
    code.push(p[13]);
    code.extend_from_slice(b"); let d=limit(4); assert(d==");
    code.push(p[14]);
    code.extend_from_slice(b"); } }\n");
    code.extend_from_slice(p);
    let mut limits = Vec::new();
    limits.push(p[11] - 48);
    limits.push(p[12] - 48);
    limits.push(p[13] - 48);
    limits.push(p[14] - 48);
    Some((code, limits))
}

#[cfg_attr(verus_keep_ghost, verus_spec(eq => ensures eq == (a@ == b@)))]
pub fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant i <= a.len() == b.len(),
            forall|j: int| 0 <= j < i ==> a@[j] == b@[j],
        decreases a.len() - i
    ))]
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    #[cfg(verus_keep_ghost)]
    vstd::prelude::proof! { assert(a@ == b@); }
    true
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Report {
    Clean,
    Updated,
    Drift,
    Invalid,
    Unproved,
    WriteFailed,
}

#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures out == match report {
    Report::Clean => (0u8, "up to date"),
    Report::Updated => (0u8, "generated SKILL.md"),
    Report::Drift => (1u8, "SKILL.md differs or is absent"),
    Report::Invalid => (2u8, "invalid policy or template"),
    Report::Unproved => (2u8, "policy verification failed"),
    Report::WriteFailed => (2u8, "could not replace SKILL.md"),
}))]
pub fn status(report: Report) -> (u8, &'static str) {
    match report {
        Report::Clean => (0, "up to date"),
        Report::Updated => (0, "generated SKILL.md"),
        Report::Drift => (1, "SKILL.md differs or is absent"),
        Report::Invalid => (2, "invalid policy or template"),
        Report::Unproved => (2, "policy verification failed"),
        Report::WriteFailed => (2, "could not replace SKILL.md"),
    }
}

#[cfg(verus_keep_ghost)]
verus! {
pub open spec fn framed(t: Seq<u8>) -> bool {
    &&& 0 < t.len() <= 65536
    &&& exists|i: int| render::valid_slot(t, i)
}
pub open spec fn content(t: Seq<u8>, p: Seq<u8>, file: Seq<u8>) -> bool {
    exists|i: int| #[trigger] render::valid_slot(t, i)
        && file == t.take(i) + policy::table(caps(p)) + t.skip(i + render::SLOT@.len())
}
}

// Only this path can call the publisher. A clean generation is a read-only no-op.
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires
        forall|arg: &[u8]| prover.requires((arg,)),
        forall|arg: &[u8]| publish.requires((arg,)),
    ensures
        (result == Report::Invalid) == (!claims(p@) || !framed(template@)),
        result == Report::Unproved ==> exists|arg: &[u8]| #[trigger] arg@ == obligations(p@)
            && prover.ensures((arg,), false),
        result != Report::Unproved && result != Report::Invalid ==> (
            (exists|arg: &[u8]| #[trigger] arg@ == obligations(p@) && prover.ensures((arg,), true))
            && (exists|file: &[u8]| content(template@, p@, #[trigger] file@)
                && if current matches Some(c) && c@ == file@ {
                    result == Report::Clean
                } else if !generate {
                    result == Report::Drift
                } else {
                    (result == Report::Updated || result == Report::WriteFailed)
                    && publish.ensures((file,), result == Report::Updated)
                })),
        !generate ==> result != Report::Updated && result != Report::WriteFailed,
))]
pub fn execute(
    generate: bool,
    p: &[u8],
    template: &[u8],
    current: Option<&[u8]>,
    prover: impl FnOnce(&[u8]) -> bool,
    publish: impl FnOnce(&[u8]) -> bool,
) -> Report {
    let (code, limits) = match challenge(p) {
        Some(data) => data,
        None => return Report::Invalid,
    };
    let table = match policy::rows(&limits) {
        Some(bytes) => bytes,
        None => return Report::Invalid,
    };
    let file = match render::render(template, &table) {
        Some(bytes) => bytes,
        None => return Report::Invalid,
    };
    let proof_input = code.as_slice();
    let expected = file.as_slice();
    if !prover(proof_input) {
        return Report::Unproved;
    }
    if let Some(found) = current {
        if same(expected, found) {
            return Report::Clean;
        }
    }
    if !generate {
        return Report::Drift;
    }
    if publish(expected) {
        Report::Updated
    } else {
        Report::WriteFailed
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == if arg@ == b"generate"@ { Some(true) }
        else if arg@ == b"check"@ { Some(false) } else { None::<bool> }
))]
pub fn mode(arg: &[u8]) -> Option<bool> {
    if same(arg, b"generate") {
        Some(true)
    } else if same(arg, b"check") {
        Some(false)
    } else {
        None
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(show =>
    ensures show == (only && arg@ == b"--version"@)
))]
pub fn version_request(arg: &[u8], only: bool) -> bool {
    only && same(arg, b"--version")
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok =>
    ensures ok == (confirmed && exited && success)
))]
pub fn accepted(confirmed: bool, exited: bool, success: bool) -> bool {
    confirmed && exited && success
}

#[cfg_attr(verus_keep_ghost, verifier::external)]
pub mod io;

#[cfg_attr(verus_keep_ghost, verifier::external)]
// verus-boundary b0abb4da6d0ccb0101879357f982f098c0419f8939cfd38835c004c61d09d829 Maps the OS argument stream and exit code to the process.
fn main() {
    std::process::exit(io::entry(std::env::args_os().skip(1)) as i32);
}

// The pinned compiler emits its stdin dep-info before the verification summary.
// A second source file, missing summary, or a single verified item is insufficient.
const FIRST: &[u8; 43] = b"\n# env-dep:VERUSDOC\nverification results:: ";
const LAST: &[u8; 20] = b" verified, 0 errors\n";

#[cfg(verus_keep_ghost)]
verus! {
pub closed spec fn complete(bytes: Seq<u8>) -> bool {
    &&& bytes.len() > FIRST@.len() + LAST@.len()
    &&& bytes.take(FIRST@.len() as int) == FIRST@
    &&& bytes.skip(bytes.len() - LAST@.len()) == LAST@
    &&& bytes[FIRST@.len() as int] >= 49
    &&& bytes[FIRST@.len() as int] >= 50 || bytes.len() > FIRST@.len() + LAST@.len() + 1
    &&& forall|j: int| FIRST@.len() <= j < bytes.len() - LAST@.len() ==> 48 <= #[trigger] bytes[j] <= 57
}
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok =>
    ensures ok == complete(bytes@)
))]
pub fn receipt(bytes: &[u8]) -> bool {
    let mut i = FIRST.len();
    if bytes.len() <= i + LAST.len() {
        return false;
    }
    let end = bytes.len() - LAST.len();
    if !same(&bytes[..i], FIRST)
        || !same(&bytes[end..], LAST)
        || bytes[i] < 49
        || (bytes[i] == 49 && end == i + 1)
    {
        return false;
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant FIRST.len() <= i <= end, end == bytes.len() - LAST.len(),
            forall|j:int| FIRST.len() <= j < i ==> 48 <= #[trigger] bytes@[j] <= 57,
        decreases end-i
    ))]
    while i < end {
        if bytes[i] < 48 || bytes[i] > 57 {
            return false;
        }
        i += 1;
    }
    true
}
