//! Kiểm đồ thị theo lô, tách ngữ cảnh và hai trục thời gian như P-M42.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Cạnh đang có mặt, kèm cờ đang chuyển.
type Present = Vec<(Uuid, bool)>;

fn leave(present: &mut Present, id: Uuid) {
    if let Some(at) = present.iter().position(|(other, _)| *other == id) {
        present.swap_remove(at);
    }
}

#[derive(Default)]
struct Active {
    /// Cạnh đang chiếm chỗ ở mỗi đầu bị giới hạn.
    holders: HashMap<Uuid, Present>,
    paths: HashMap<Uuid, HashMap<Uuid, Present>>,
    /// Có thì gom mọi cạnh ở chỗ vượt số hay vòng, thay vì từ chối ở chỗ đầu tiên.
    broken: Option<BTreeSet<Uuid>>,
}

impl Active {
    // Có đường từ `start` tới `end` không. `incoming` là đã đi qua một cạnh đang chuyển;
    // chưa thì đường đi phải qua ít nhất một cạnh như vậy.
    fn reaches(&self, start: Uuid, end: Uuid, incoming: bool) -> bool {
        let mut stack = vec![(start, incoming)];
        let mut visited = HashSet::new();
        while let Some((node, incoming)) = stack.pop() {
            if node == end && incoming {
                return true;
            }
            if visited.insert((node, incoming))
                && let Some(next) = self.paths.get(&node)
            {
                stack.extend(next.iter().map(|(to, edges)| {
                    (*to, incoming || edges.iter().any(|(_, incoming)| *incoming))
                }))
            }
        }
        false
    }

    // Mọi cạnh cùng nằm trên một vòng với cạnh `source` → `target` sắp thêm.
    fn loop_through(&self, source: Uuid, target: Uuid) -> Vec<Uuid> {
        let reached = |start: Uuid, next: &HashMap<Uuid, Vec<Uuid>>| {
            let mut stack = vec![start];
            let mut seen = HashSet::new();
            while let Some(node) = stack.pop() {
                if seen.insert(node) {
                    stack.extend(next.get(&node).into_iter().flatten())
                }
            }
            seen
        };
        let (mut onward, mut back) = (HashMap::<_, Vec<_>>::new(), HashMap::<_, Vec<_>>::new());
        for (&from, next) in &self.paths {
            for &to in next.keys() {
                onward.entry(from).or_default().push(to);
                back.entry(to).or_default().push(from);
            }
        }
        let (after, before) = (reached(target, &onward), reached(source, &back));
        self.paths
            .iter()
            .filter(|(from, _)| after.contains(from))
            .flat_map(|(_, next)| next.iter().filter(|(to, _)| before.contains(to)))
            .flat_map(|(_, edges)| edges.iter().map(|(id, _)| *id))
            .collect()
    }

    // Thêm một đường đi, từ chối khi khép một vòng có cạnh đang chuyển. Vòng chỉ gồm cạnh đã có
    // ở đích thì không do lượt chuyển này gây ra, như `graph::validate`. Loại không hướng giữ
    // luật cũ: đi tới rồi quay lại cùng một cạnh không phải là vòng.
    fn link(&mut self, m: &TypeMember, directed: bool, incoming: bool) -> Result<(), AppError> {
        let r = &m.relation;
        if self.reaches(r.target, r.source, incoming || !directed) {
            let edges = self.loop_through(r.source, r.target);
            let Some(broken) = &mut self.broken else {
                return Err(invalid_fields([("target_id", "cycle")]).with_detail(m.detail()));
            };
            if directed {
                broken.extend(edges);
                broken.insert(r.id);
            }
        }
        for (a, b) in [(r.source, r.target), (r.target, r.source)] {
            if !directed || a == r.source {
                let edges = self.paths.entry(a).or_default().entry(b).or_default();
                edges.push((r.id, incoming));
            }
        }
        Ok(())
    }

    fn change(
        &mut self,
        (m, incoming): (&TypeMember, bool),
        rules: &graph::Rules,
        add: bool,
    ) -> Result<(), AppError> {
        let r = &m.relation;
        if add && rules.acyclic {
            self.link(m, rules.directed, incoming)?;
        }
        // Chuyển sang `parent` giữ được biến thể «nuôi» vì loại mẫu có biến thể này.
        let counted = rules.counts(r.variant.as_deref());
        for (a, b, side) in [
            (r.source, r.target, "source"),
            (r.target, r.source, "target"),
        ] {
            if counted
                && let Some(max) = rules.limit
                && (!rules.directed || rules.side.as_deref() == Some(side))
            {
                let held = self.holders.entry(a).or_default();
                if add {
                    held.push((r.id, incoming));
                    // Chỗ vượt số chỉ gồm cạnh đã có thì không do lượt chuyển này gây ra, như
                    // `graph::validate` chỉ đếm ở hai đầu của cạnh đang thêm.
                    if held.len() as i64 > max && held.iter().any(|(_, incoming)| *incoming) {
                        let Some(broken) = &mut self.broken else {
                            return Err(invalid_fields([("type_id", "max_count_exceeded")])
                                .with_detail(m.detail()));
                        };
                        broken.extend(held.iter().map(|(id, _)| *id));
                    }
                } else {
                    leave(held, r.id);
                }
            }
            if !add
                && rules.acyclic
                && (!rules.directed || a == r.source)
                && let Some(out) = self.paths.get_mut(&a)
                && let Some(edges) = out.get_mut(&b)
            {
                leave(edges, r.id);
                if edges.is_empty() {
                    out.remove(&b);
                }
            }
        }
        Ok(())
    }
}

/// Mọi quan hệ đang nằm ở chỗ vượt số hay trên một vòng của loại, như sau khi gộp hồ sơ. Loại không
/// hướng giữ luật vòng cũ của `link`, nên vòng của nó không được kể.
pub(super) fn standing(
    tx: &Transaction,
    rules: &graph::Rules,
    members: &[TypeMember],
) -> Result<BTreeSet<Uuid>, AppError> {
    if !rules.acyclic && rules.limit.is_none() {
        return Ok(BTreeSet::new());
    }
    let mut active = Active {
        broken: Some(BTreeSet::new()),
        ..Active::default()
    };
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for m in members.iter().filter(|m| !m.archived) {
        groups.entry(m.relation.context).or_default().push(m);
    }
    for (context, group) in groups {
        sweep(&mut active, &group, 0, rules, &chapter_order(tx, context)?)?;
        // Mỗi ngữ cảnh là một đồ thị riêng.
        (active.holders, active.paths) = Default::default();
    }
    Ok(active.broken.unwrap_or_default())
}

// Mọi Chương có chỗ, kể cả Chương ở Lưu trữ.
fn chapter_order(tx: &Transaction, context: Uuid) -> Result<HashMap<Uuid, usize>, AppError> {
    let mut q = tx.prepare(
        "SELECT chapter_id FROM chapter_placements
         WHERE context_id=?1 ORDER BY sort_key,chapter_id",
    )?;
    Ok(q.query_map([context.as_bytes()], |r| uuid(r, 0))?
        .enumerate()
        .map(|(i, id)| id.map(|key| (key, i)))
        .collect::<rusqlite::Result<_>>()?)
}

pub(super) fn validate(
    tx: &Transaction,
    rules: &graph::Rules,
    existing: &[TypeMember],
    rows: &[TypeMember],
) -> Result<(), AppError> {
    if !rules.acyclic && rules.limit.is_none() {
        return Ok(());
    }
    let mut groups = BTreeMap::<_, (usize, Vec<_>)>::new();
    for m in rows.iter().filter(|m| !m.archived) {
        groups.entry(m.relation.context).or_default();
    }
    for (old, m) in existing
        .iter()
        .map(|m| (true, m))
        .chain(rows.iter().map(|m| (false, m)))
        .filter(|(_, m)| !m.archived)
    {
        if let Some((count, group)) = groups.get_mut(&m.relation.context) {
            *count += usize::from(old);
            group.push(m)
        }
    }
    let positions: HashMap<_, _> = rows
        .iter()
        .enumerate()
        .map(|(i, m)| ((m.relation.context, m.relation.id), i))
        .collect();
    let mut failure = None;
    let mut earliest = rows.len();
    for (context, (count, group)) in groups {
        let order = chapter_order(tx, context)?;
        let check =
            |group: &[&TypeMember]| sweep(&mut Active::default(), group, count, rules, &order);
        if let Err(error) = check(&group) {
            // Thứ tự biên khác thứ tự chuyển. Khi lỗi, tìm tiền tố ngắn nhất
            // làm hỏng đồ thị trên dữ liệu đã tải, không đọc lại từng cặp.
            let mut low = count;
            let mut high = group.len();
            let mut first = error;
            while high - low > 1 {
                let mid = low + (high - low) / 2;
                match check(&group[..mid]) {
                    Ok(()) => low = mid,
                    Err(e) => {
                        first = e;
                        high = mid
                    }
                }
            }
            let member = group[high - 1];
            let index = positions[&(context, member.relation.id)];
            if index < earliest {
                earliest = index;
                failure = Some(first.with_detail(member.detail()));
            }
        }
    }
    failure.map_or(Ok(()), Err)
}

// `existing` cạnh đầu của `group` đã có ở loại đích, phần còn lại đang chuyển sang.
fn sweep(
    active: &mut Active,
    group: &[&TypeMember],
    existing: usize,
    rules: &graph::Rules,
    order: &HashMap<Uuid, usize>,
) -> Result<(), AppError> {
    let edges = || group.iter().enumerate().map(|(i, m)| (*m, i >= existing));
    // Cha mẹ «Trước truyện» hay chưa rõ lúc nào vẫn góp đường đi vào mọi lát, như `graph`.
    for (m, incoming) in edges().filter(|(m, _)| rules.timeless(&m.relation.spans)) {
        active.link(m, rules.directed, incoming)?
    }
    for edge in edges().filter(|(m, _)| m.relation.spans.is_empty()) {
        active.change(edge, rules, true)?
    }
    let mut events = vec![];
    for (i, edge) in edges()
        .enumerate()
        .filter(|(_, (m, _))| m.relation.spans.iter().any(|s| s.between().is_some()))
    {
        // Cạnh suốt Truyện cũng giao với khoảng có biên chưa rõ.
        active.change(edge, rules, true)?;
        active.change(edge, rules, false)?;
        for span in &edge.0.relation.spans {
            if let Some((axis, start, end)) = graph::interval(span, order) {
                events.push((axis, start, true, i));
                events.push((axis, end, false, i));
            }
        }
    }
    // Biên hữu hạn hoặc +∞. Hai dấu của số 0 bằng nhau, bỏ trước khi thêm.
    events.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.2.cmp(&b.2))
            .then(a.3.cmp(&b.3))
    });
    let mut depth = vec![0usize; group.len()];
    for (_, _, add, i) in events {
        if add {
            depth[i] += 1
        } else {
            depth[i] -= 1
        }
        if depth[i] == usize::from(add) {
            active.change((group[i], i >= existing), rules, add)?
        }
    }
    Ok(())
}
