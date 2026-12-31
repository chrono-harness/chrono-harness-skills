//! Insert the generated decision rows without normalizing the author's text.
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

pub const SLOT: &[u8; 22] = b"<!-- chrono-skills -->";
const LIMIT: usize = 65_536;

#[cfg(verus_keep_ghost)]
verus! {
pub open spec fn marker(s: Seq<u8>, i: int) -> bool {
    &&& 0 <= i && i + SLOT@.len() <= s.len()
    &&& forall|j: int| 0 <= j < SLOT@.len() ==> s[i + j] == SLOT@[j]
}

pub open spec fn newline(s: Seq<u8>, i: int) -> bool {
    0 <= i < s.len() && (s[i] == 10 || (s[i] == 13 && i + 1 < s.len() && s[i + 1] == 10))
}

pub open spec fn fence(s: Seq<u8>, i: int) -> bool {
    &&& 0 <= i && i + 3 < s.len()
    &&& i == 0 || s[i - 1] == 10
    &&& s[i] == 45 && s[i + 1] == 45 && s[i + 2] == 45
    &&& newline(s, i + 3)
}

pub open spec fn valid_slot(s: Seq<u8>, i: int) -> bool {
    &&& marker(s, i)
    &&& forall|j: int| #[trigger] marker(s, j) ==> j == i
    &&& fence(s, 0)
    &&& exists|j: int| 0 < j && j + 3 < i && #[trigger] fence(s, j)
    &&& 0 < i && s[i - 1] == 10
    &&& i + SLOT@.len() == s.len() || newline(s, i + SLOT@.len())
}
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok =>
    requires i <= s.len(),
    ensures ok == newline(s@, i as int)
))]
fn is_newline(s: &[u8], i: usize) -> bool {
    i < s.len() && (s[i] == b'\n' || (s[i] == b'\r' && i + 1 < s.len() && s[i + 1] == b'\n'))
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok =>
    requires i <= s.len(),
    ensures ok == fence(s@, i as int)
))]
fn is_fence(s: &[u8], i: usize) -> bool {
    s.len() - i > 3
        && (i == 0 || s[i - 1] == b'\n')
        && s[i] == b'-'
        && s[i + 1] == b'-'
        && s[i + 2] == b'-'
        && is_newline(s, i + 3)
}

#[cfg_attr(verus_keep_ghost, verus_spec(found =>
    requires stop <= s.len(),
    ensures found == (exists|j: int| 0 < j && j + 3 < stop && #[trigger] fence(s@, j))
))]
fn closed_before(s: &[u8], stop: usize) -> bool {
    let mut i = 1;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant stop <= s.len(), i >= 1,
            forall|j: int| 0 < j < i ==> !#[trigger] fence(s@, j),
        decreases stop - i
    ))]
    while i < stop && stop - i > 3 {
        if is_fence(s, i) {
            return true;
        }
        i += 1;
    }
    false
}

// Search raw bytes, including examples and metadata, so an inline second marker cannot hide.
#[cfg_attr(verus_keep_ghost, verus_spec(pos =>
    requires start <= s.len(),
    ensures start <= pos <= s.len(),
        pos < s.len() ==> marker(s@, pos as int),
        forall|j: int| start <= j < pos ==> !#[trigger] marker(s@, j)
))]
fn find_marker(s: &[u8], start: usize) -> usize {
    let mut i = start;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant start <= i <= s.len(),
            forall|j: int| start <= j < i ==> !#[trigger] marker(s@, j),
        decreases s.len() - i
    ))]
    while i < s.len() {
        if s[i..].starts_with(SLOT) {
            return i;
        }
        i += 1;
    }
    s.len()
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures final(dest)@ == old(dest)@ + bytes@
))]
fn append(dest: &mut Vec<u8>, bytes: &[u8]) {
    dest.extend_from_slice(bytes);
}

/// Replace the one standalone marker after front matter. Leave even its line ending intact.
/// The caller checks UTF-8 and supplies the rendered rows without the marker line's terminator.
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        result.is_some() == (0 < source.len() <= 65536 && 0 < rows.len() <= 65536
            && exists|i: int| valid_slot(source@, i)),
        result.is_some() ==> (exists|i: int| #[trigger] valid_slot(source@, i)
            && result.unwrap()@ == source@.take(i) + rows@ + source@.skip(i + SLOT@.len()))
))]
pub fn render(source: &[u8], rows: &[u8]) -> Option<Vec<u8>> {
    if source.is_empty() || source.len() > LIMIT || rows.is_empty() || rows.len() > LIMIT {
        return None;
    }
    let i = find_marker(source, 0);
    if i == source.len() || find_marker(source, i + 1) != source.len() {
        return None;
    }
    let end = i + SLOT.len();
    if !is_fence(source, 0)
        || !closed_before(source, i)
        || i == 0
        || source[i - 1] != b'\n'
        || !(end == source.len() || is_newline(source, end))
    {
        return None;
    }
    #[cfg(verus_keep_ghost)]
    vstd::prelude::proof! {
        assert(valid_slot(source@, i as int));
    }
    let mut result = Vec::with_capacity(source.len() - SLOT.len() + rows.len());
    append(&mut result, &source[..i]);
    append(&mut result, rows);
    append(&mut result, &source[end..]);
    #[cfg(verus_keep_ghost)]
    vstd::prelude::proof! {
        assert(result@ =~= source@.take(i as int) + rows@ + source@.skip(end as int));
    }
    Some(result)
}
