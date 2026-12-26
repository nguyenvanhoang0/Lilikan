//! P-A71: phân biệt dòng sổ đã bền với thân chưa từng được nạp.
use super::{
    AppError, BTreeMap, BTreeSet, Connection, ImportLocalState, ImportRows, OBJECTS, Parent,
    Reconciliation, RestoreCodecRegistry, Uuid, read_object, require_uuid, text,
};

impl<'a> Reconciliation<'a> {
    pub(super) fn find_unfinished(
        &mut self,
        db: &Connection,
        source: ImportRows<'a>,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<(), AppError> {
        if source.modules.is_empty() {
            return Ok(());
        }
        // Không có chỉ mục theo đích. Quét một lần, chỉ giữ bằng chứng liên quan
        // tới gói này. Khóa có thể là codec:id hoặc codec:kind:id.
        let mut bodies = BTreeSet::new();
        let mut created = BTreeSet::new();
        let mut query = db.prepare_cached(
            "SELECT r.target_id, r.target_kind, r.item_key,
                    j.phase <> 'done' AND r.result <> 'reuse'
             FROM op_item_results r JOIN op_jobs j USING(job_id)
             WHERE j.job_kind='vault_import' AND r.target_id IS NOT NULL
             AND r.target_kind IS NOT NULL AND r.result IN ('take_incoming','copy','reuse')",
        )?;
        let mut receipts = query.query([])?;
        while let Some(row) = receipts.next()? {
            let id = Uuid::from_bytes(row.get(0)?);
            if !self.namespaces.contains_key(&id) {
                continue;
            }
            let kind: String = row.get(1)?;
            let key: String = row.get(2)?;
            let Some((prefix, _)) = key.split_once(':') else {
                continue;
            };
            // Tái dùng không chứng minh lượt nhập đã tạo cha hoặc dòng sổ.
            if row.get::<_, bool>(3)?
                && prefix == kind
                && (kind == OBJECTS || self.parent_kinds.get(&id).copied() == Some(kind.as_str()))
            {
                created.insert(id);
            }
            if let Some((name, _)) = source.modules.get_key_value(prefix) {
                bodies.insert((name.as_str(), kind, id));
            }
        }
        if created.is_empty() {
            return Ok(());
        }
        for (name, rows) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            // Một lô ghi nguyên nhóm. Chỉ một con đã có cũng buộc so cả nhóm.
            let mut groups = BTreeMap::new();
            for record in rows {
                let kind = text(record, "kind")?;
                let id = require_uuid(record, "id")?;
                let absent = !bodies.contains(&(name.as_str(), kind.to_owned(), id));
                if let Some(parent) = self.child_parent(kind, id) {
                    if !created.contains(&parent.1) || self.copies_object(parent.1) {
                        continue;
                    }
                    let pending = groups.entry(parent).or_insert(true);
                    if !absent {
                        *pending = false;
                    }
                    if *pending {
                        // Tác giả có thể tạo con giữa hai lượt. Hậu kiểm nhận ra
                        // dữ liệu đã có ngay cả khi chưa có biên nhận nhập.
                        match codec.verify(db, std::slice::from_ref(record)) {
                            Ok(()) => *pending = false,
                            Err(e) if e.code == "io.unreadable" => {}
                            Err(e) => return Err(e),
                        }
                    }
                } else if absent
                    && created.contains(&id)
                    && self.existing_modules.contains(&(OBJECTS, id))
                    && read_object(db, id)?.is_some_and(|o| {
                        o.kind == kind && o.import_state() == Some(ImportLocalState::Present)
                    })
                {
                    self.existing_modules.remove(&(OBJECTS, id));
                    self.unfinished_objects.insert(id);
                }
            }
            for (parent, pending) in groups {
                if pending
                    && read_object(db, parent.1)?.is_some_and(|o| {
                        o.kind == parent.0 && o.import_state() == Some(ImportLocalState::Present)
                    })
                {
                    self.unfinished_children.insert((name.as_str(), parent));
                }
            }
        }
        Ok(())
    }

    pub(in crate::foundation::n1_vault::import) fn unfinished_object(&self, id: Uuid) -> bool {
        self.unfinished_objects.contains(&id)
    }
    pub(in crate::foundation::n1_vault::import) fn unfinished_group(
        &self,
        name: &str,
        parent: Parent,
    ) -> bool {
        self.unfinished_children.contains(&(name, parent))
    }
}
