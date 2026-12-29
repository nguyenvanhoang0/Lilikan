//! Gọi thẳng bước chọn cách nạp con. Ca qua cả lượt nhập ở `import/tests/outside_package/`.
use rusqlite::Connection;

use super::*;
use crate::{
    common::file_ops::TempDir,
    foundation::n1_vault::{
        import::{reconcile::ImportRows, records::CompareRows},
        object_registry::create_object,
        package::{RestoreCodec, RestoreCodecRegistry},
        storage::{DbFile, Vault},
    },
};

const PARENT: Uuid = Uuid::from_u128(1);
const KIND: &str = "wiki_profile";

struct Codec;

impl RestoreCodec for Codec {
    fn name(&self) -> &str {
        "wiki"
    }
    fn import_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        (row["kind"] == "test_child").then_some(("profile_id", KIND))
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        unreachable!("only the plan is built")
    }
    fn load(&self, _: &Transaction<'_>, _: &[Value]) -> Result<(), AppError> {
        unreachable!("only the plan is built")
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        unreachable!("only the plan is built")
    }
}

// Nghiệm thu P-C33 dòng 4 (P-A48): kho và lựa chọn giống nhau, chỉ khác việc này đã thay hay
// vừa tạo cha. Hai lối ra cùng ghi `take_incoming`, nên nhầm lối thì biên nhận không lộ ra.
#[test]
fn replaced_parent_replaces_children_and_new_parent_adds_them() {
    let dir = TempDir::new();
    let vault = Vault::open(&dir.0).unwrap();
    let core = [json!({"kind":"object","object_id":PARENT,"object_kind":KIND})];
    let modules = BTreeMap::from([(
        "wiki".to_owned(),
        vec![
            json!({"kind":KIND,"id":PARENT}),
            json!({"kind":"test_child","id":Uuid::from_u128(2),"profile_id":PARENT}),
        ],
    )]);
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&Codec).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, PARENT, KIND, None, 1)?;
            let plan = Reconciliation::inspect(
                tx,
                ImportRows {
                    core: &core,
                    modules: &modules,
                },
                &[(PARENT, ImportDecision::TakeIncoming)].into(),
                &mut CompareRows::default(),
                &Default::default(),
                &codecs,
                &|id, _| id,
            )?;
            // Lô mô-đun báo cha đã thay là `reuse`, cha vừa tạo là `take_incoming`.
            for (result, replaced) in [("reuse", true), ("take_incoming", false)] {
                let mut effects = ParentEffects::default();
                effects.observe(&plan, &modules["wiki"][0], "wiki", result);
                // Nhóm con giống hệt ở máy cũng không được lấn kết quả của cha.
                for reusable in [false, true] {
                    let action = effects.action(tx, &plan, (KIND, PARENT), reusable)?;
                    if replaced {
                        assert!(matches!(action, Action::Replace), "{}", action.result());
                    } else {
                        assert!(matches!(action, Action::Add), "{}", action.result());
                    }
                }
            }
            Ok(())
        })
        .unwrap();
}
