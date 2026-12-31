// limits: 2210
use vstd::prelude::*;

verus! {
pub fn limit(operation: u8) -> (maximum: u8)
    ensures
        operation == 1 || operation == 2 ==> maximum == 2,
        operation == 3 ==> maximum == 1,
        operation == 0 || operation > 3 ==> maximum == 0,
{
    match operation {
        1 | 2 => 2,
        3 => 1,
        _ => 0,
    }
}
}
