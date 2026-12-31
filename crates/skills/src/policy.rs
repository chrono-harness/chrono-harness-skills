//! Limits and requests use 0 = disabled, 1 = once, 2 = ongoing.
//! Authority uses 0 = denied, 1 = unknown, 2 = granted.
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
pub open spec fn outcome(c: u8, q: u8, g: u8, up: bool, empty: bool) -> u8 {
    if !(1 <= c <= 2 && 1 <= q <= 2 && 1 <= g <= 2) { 0 }
    else if !up || g != 2 { 1 }
    else if empty { if c == 2 && q == 2 { 5 } else { 4 } }
    else if c == 2 && q == 2 { 3 }
    else { 2 }
}

pub open spec fn word(action: u8) -> Seq<u8> {
    match action {
        1 => b"Defer"@,
        2 => b"Run once"@,
        3 => b"Continue"@,
        4 => b"Finish"@,
        5 => b"Rotate"@,
        _ => b"Skip"@,
    }
}

pub open spec fn line(op: u8, c: u8) -> Seq<u8> {
    b"\n| "@ + seq![op] + b" | "@ + word(outcome(c,2,0,true,false))
        + b" | "@ + word(outcome(c,2,1,true,false))
        + b" | "@ + word(outcome(c,1,2,true,false))
        + b" | "@ + word(outcome(c,1,2,true,true))
        + b" | "@ + word(outcome(c,2,2,true,false))
        + b" | "@ + word(outcome(c,2,2,true,true)) + b" |"@
}

pub open spec fn legal(c: Seq<u8>) -> bool {
    c.len() == 4 && c[0] <= 2 && c[1] <= 2 && c[2] <= 2 && c[3] <= 2
}

pub open spec fn table(c: Seq<u8>) -> Seq<u8> {
    b"| Operation | Unrequested or denied | Missing authority or unavailable | Once | Once, empty | Ongoing | Ongoing, empty |\n|---|---|---|---|---|---|---|"@
        + line(49, c[0]) + line(50, c[1]) + line(51, c[2]) + line(52, c[3])
}
}

#[cfg_attr(verus_keep_ghost, verus_spec(r =>
    ensures
        r == outcome(cap, request, grant, available, empty),
        r >= 2 ==> 1 <= cap <= 2 && 1 <= request <= 2 && grant == 2 && available,
        (r == 3 || r == 5) ==> cap == 2 && request == 2,
        cap == 2 && request == 2 && grant == 2 && available && empty ==> r == 5,
        r <= 5,
))]
pub fn decide(cap: u8, request: u8, grant: u8, available: bool, empty: bool) -> u8 {
    if cap == 0 || request == 0 || grant == 0 || cap > 2 || request > 2 || grant > 2 {
        return 0;
    }
    if grant == 1 || !available {
        return 1;
    }
    if cap == 1 || request == 1 {
        if empty {
            4
        } else {
            2
        }
    } else if empty {
        5
    } else {
        3
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(r => ensures r@ == word(action)))]
fn label(action: u8) -> &'static [u8] {
    match action {
        1 => b"Defer",
        2 => b"Run once",
        3 => b"Continue",
        4 => b"Finish",
        5 => b"Rotate",
        _ => b"Skip",
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures final(out)@ == old(out)@ + line(op, cap)
))]
fn append_row(out: &mut Vec<u8>, op: u8, cap: u8) {
    out.extend_from_slice(b"\n| ");
    out.push(op);
    out.extend_from_slice(b" | ");
    out.extend_from_slice(label(decide(cap, 2, 0, true, false)));
    out.extend_from_slice(b" | ");
    out.extend_from_slice(label(decide(cap, 2, 1, true, false)));
    out.extend_from_slice(b" | ");
    out.extend_from_slice(label(decide(cap, 1, 2, true, false)));
    out.extend_from_slice(b" | ");
    out.extend_from_slice(label(decide(cap, 1, 2, true, true)));
    out.extend_from_slice(b" | ");
    out.extend_from_slice(label(decide(cap, 2, 2, true, false)));
    out.extend_from_slice(b" | ");
    out.extend_from_slice(label(decide(cap, 2, 2, true, true)));
    out.extend_from_slice(b" |");
}

#[cfg_attr(verus_keep_ghost, verus_spec(r =>
    ensures r.is_some() == legal(caps@), r.is_some() ==> r.unwrap()@ == table(caps@)
))]
pub fn rows(caps: &[u8]) -> Option<Vec<u8>> {
    if caps.len() != 4 || caps[0] > 2 || caps[1] > 2 || caps[2] > 2 || caps[3] > 2 {
        return None;
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"| Operation | Unrequested or denied | Missing authority or unavailable | Once | Once, empty | Ongoing | Ongoing, empty |\n|---|---|---|---|---|---|---|");
    append_row(&mut out, b'1', caps[0]);
    append_row(&mut out, b'2', caps[1]);
    append_row(&mut out, b'3', caps[2]);
    append_row(&mut out, b'4', caps[3]);
    Some(out)
}
