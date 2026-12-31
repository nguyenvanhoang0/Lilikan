//! Nghiệm thu P-E36: điều còn thiếu làm từ xưng hô chưa chốt (MD-214).
use super::*;

fn gaps(g: &Family, ego: usize) -> KinshipGaps {
    g.f.vault
        .read_transaction(DbFile::Workspace, |tx| {
            kinship_gaps(tx, g, &g.line, g.f.context, g.ids[ego], None)
        })
        .unwrap()
}
fn sorted(g: &Family, people: &[usize]) -> Vec<Uuid> {
    let mut ids: Vec<_> = people.iter().map(|&i| g.ids[i]).collect();
    ids.sort();
    ids
}

#[test]
fn names_only_what_would_change_a_term() {
    let mut g = Family::example();
    // Tú là em họ hay anh, chị họ: thiếu cả giới tính lẫn thứ bậc. Chú Sơn, thím Lan chỉ thiếu
    // thứ bậc. Hạnh chưa ghi giới tính nhưng không đổi được từ nào.
    let found = gaps(&g, 0);
    assert_eq!(found.gender, sorted(&g, &[5]));
    assert_eq!(found.seniority, sorted(&g, &[3, 4, 5]));
    // Chưa biết Hải là cha hay mẹ thì ông Lạc cũng chưa rõ nội hay ngoại: chỉ hỏi Hải.
    g.gender[1] = None;
    assert_eq!(gaps(&g, 0).gender, sorted(&g, &[1, 5]));
    // «Khác» là đã ghi, không hỏi lại.
    g.gender[5] = Some(Other);
    assert_eq!(gaps(&g, 0).gender, sorted(&g, &[1]));
}
