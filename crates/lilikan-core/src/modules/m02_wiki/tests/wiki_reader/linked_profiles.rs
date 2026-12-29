use super::{WikiReadProvider, create, provider, validate_output};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, OpId, StoryId},
    },
    contracts::{fixture::FixtureProvider, wiki::v1::*},
    foundation::{
        n1_vault::{archive::ArchiveOperation, storage::DbFile},
        n3_editor::{DocKind, EdDocCreateReq, anchor, create_doc},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        lifecycle::{merge_profiles, purge_profile},
        profile::archive_profile,
        tests::{HANH, OTHER_PROFILE, STORY, sample_vault, set_wiki_level},
    },
};
use rusqlite::{Transaction, params};
use serde_json::json;
use uuid::Uuid;

const DOC: Uuid = Uuid::from_u128(0x14);
const CONTEXT: Uuid = Uuid::from_u128(0x11);
const ORIGINAL_REVISION: Uuid = Uuid::from_u128(0x16);
const ORIGINAL_ANCHOR: Uuid = Uuid::from_u128(0x17);
const EMPTY_DOC: Uuid = Uuid::from_u128(0x503);
const OWNER: &str = "m04_tl";

fn add_revision(tx: &Transaction<'_>, revision: Uuid) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO doc_revisions
            (revision_id, doc_id, version_id, context_id, content_key, save_kind, saved_utc_ms, write_seq)
         SELECT ?1, doc_id, version_id, context_id, content_key, save_kind, saved_utc_ms + 1, (SELECT MAX(write_seq) + 1 FROM doc_revisions)
         FROM doc_revisions WHERE revision_id = ?2",
        params![revision.as_bytes(), ORIGINAL_REVISION.as_bytes()],
    )?;
    Ok(())
}

fn bind(
    tx: &Transaction<'_>,
    anchor: Uuid,
    revision: Uuid,
    binding_no: i64,
    attachment: &str,
) -> Result<(), AppError> {
    // Giữ căn cứ cũ và đổi con trỏ như N3. Kho mẫu chỉ chứa blob tượng trưng cho revision.
    tx.execute(
        "INSERT INTO anchor_revisions
            (anchor_id, binding_no, doc_id, revision_id, start_paragraph_id, start_offset,
             end_paragraph_id, end_offset, attachment_code, bound_utc_ms)
         VALUES (?1, ?2, ?3, ?4, 'p1', 0, 'p1', 1, ?5, ?2)",
        params![
            anchor.as_bytes(),
            binding_no,
            DOC.as_bytes(),
            revision.as_bytes(),
            attachment
        ],
    )?;
    tx.execute(
        "UPDATE text_anchors SET current_binding_no = ?2 WHERE anchor_id = ?1",
        params![anchor.as_bytes(), binding_no],
    )?;
    Ok(())
}

fn decide(
    tx: &Transaction<'_>,
    anchor: Uuid,
    binding_no: i64,
    profile: Uuid,
    decision: &str,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_text_links
            (link_id, profile_id, context_id, anchor_id, binding_no, confirm_code, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?5)",
        params![
            Uuid::new_v4().as_bytes(),
            // Từ P-M93, hàng từ chối không gắn hồ sơ nào.
            (decision == "confirmed").then_some(profile.as_bytes()),
            CONTEXT.as_bytes(),
            anchor.as_bytes(),
            binding_no,
            decision
        ],
    )?;
    Ok(())
}

fn add_link(
    tx: &Transaction<'_>,
    revision: Uuid,
    profile: Uuid,
    decision: &str,
) -> Result<Uuid, AppError> {
    let anchor = Uuid::new_v4();
    tx.execute(
        "INSERT INTO text_anchors (anchor_id, doc_id, context_id, anchor_role, owner_part, created_utc_ms)
         VALUES (?1, ?2, ?3, 'scene_prose', ?4, 1)",
        params![anchor.as_bytes(), DOC.as_bytes(), CONTEXT.as_bytes(), OWNER],
    )?;
    bind(tx, anchor, revision, 1, "exact")?;
    decide(tx, anchor, 1, profile, decision)?;
    Ok(anchor)
}

fn request(revision_id: Option<Uuid>) -> LinkedProfilesRequest {
    LinkedProfilesRequest {
        doc_id: DOC,
        revision_id,
    }
}

fn assert_linked(
    tx: &Transaction<'_>,
    revision_id: Option<Uuid>,
    expected: &[(Uuid, i64)],
) -> Result<(), AppError> {
    assert_linked_request(tx, request(revision_id), expected)
}

fn assert_linked_request(
    tx: &Transaction<'_>,
    request: LinkedProfilesRequest,
    expected: &[(Uuid, i64)],
) -> Result<(), AppError> {
    let expected: Vec<_> = expected
        .iter()
        .map(|&(profile_id, link_count)| LinkedProfile {
            profile_id,
            link_count,
        })
        .collect();
    let actual = provider().linked_profiles(tx, request.clone())?;
    assert_eq!(actual, expected, "Request {request:?}");
    let fixture = FixtureProvider::new()?.linked_profiles(&(), request)?;
    assert_eq!(fixture, expected);
    for result in [actual, fixture] {
        validate_output(
            json!({"type":"array","items":{"$ref":"#/$defs/LinkedProfile"}}),
            &json!(result),
        );
    }
    Ok(())
}

#[test]
fn linked_profiles_groups_redirects_keeps_archived_and_filters_revision() {
    // Nghiệm thu P-M33: r6 chỉ có Hạnh, r7 cộng hồ sơ gộp và bỏ hồ sơ bị từ chối.
    let (_dir, vault) = sample_vault();
    let merged = Uuid::from_u128(0x501);
    let rejected = Uuid::from_u128(0x502);
    create(&vault, STORY, merged, "X", &["character"]);
    create(&vault, STORY, rejected, "Hồ Tâm", &["character"]);
    merge_profiles(&vault, OpId::new(), merged, HANH, 4).unwrap();
    archive_profile(
        &vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: OTHER_PROFILE,
            reason: None,
            now: 5,
        },
    )
    .unwrap();

    vault
        .write(DbFile::Workspace, |tx| {
            let r6 = Uuid::from_u128(0x106);
            let r7 = Uuid::from_u128(0x107);
            add_revision(tx, r6)?;
            add_revision(tx, r7)?;
            let hanh = add_link(tx, r6, HANH, "confirmed")?;
            assert_linked(tx, Some(r6), &[(HANH, 1)])?;

            bind(tx, ORIGINAL_ANCHOR, r7, 2, "relinked")?;
            add_link(tx, r7, merged, "confirmed")?;
            add_link(tx, r7, rejected, "rejected")?;
            let tied = provider().linked_profiles(tx, request(Some(r7)))?;
            assert_eq!(
                tied,
                [
                    LinkedProfile {
                        profile_id: HANH,
                        link_count: 1
                    },
                    LinkedProfile {
                        profile_id: OTHER_PROFILE,
                        link_count: 1
                    }
                ]
            );

            bind(tx, hanh, r7, 2, "relinked")?;
            assert_linked(tx, Some(r7), &[(HANH, 2), (OTHER_PROFILE, 1)])?;
            let conn: &rusqlite::Connection = tx;
            assert_eq!(
                WikiReadProvider.linked_profiles(conn, request(Some(r7)))?,
                provider().linked_profiles(tx, request(Some(r7)))?
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn linked_profiles_follows_current_binding_without_new_confirmation() {
    // Nghiệm thu P-M33 theo TL: F5 giữ lần 1 nhưng đi theo lần 2 sang revision khác.
    let (_dir, vault) = sample_vault();
    vault
        .write(DbFile::Workspace, |tx| {
            let revision = Uuid::from_u128(0x100);
            add_revision(tx, revision)?;
            bind(tx, ORIGINAL_ANCHOR, revision, 2, "relinked")?;
            let saved_binding: i64 = tx.query_row(
                "SELECT binding_no FROM wiki_text_links WHERE anchor_id = ?1",
                [ORIGINAL_ANCHOR.as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(saved_binding, 1);
            assert_linked(tx, Some(revision), &[(OTHER_PROFILE, 1)])?;
            assert_linked(tx, None, &[(OTHER_PROFILE, 1)])?;
            assert_linked(tx, Some(ORIGINAL_REVISION), &[])
        })
        .unwrap();
}

#[test]
fn linked_profiles_counts_a_reconfirmed_fuzzy_binding_once() {
    // Nghiệm thu P-M33 theo TL: lần fuzzy đã gắn có thể dùng, hai xác nhận vẫn là một neo.
    let (_dir, vault) = sample_vault();
    vault.write(DbFile::Workspace, |tx| {
        let revision = Uuid::from_u128(0x101);
        add_revision(tx, revision)?;
        bind(tx, ORIGINAL_ANCHOR, revision, 2, "fuzzy")?;
        assert_linked(tx, Some(revision), &[(OTHER_PROFILE, 1)])?;
        decide(tx, ORIGINAL_ANCHOR, 2, OTHER_PROFILE, "confirmed")?;
        assert_linked(tx, Some(revision), &[(OTHER_PROFILE, 1)])?;

        // Quyết định ở ngữ cảnh khác không thay xác nhận của neo.
        bind(tx, ORIGINAL_ANCHOR, revision, 3, "fuzzy")?;
        decide(tx, ORIGINAL_ANCHOR, 3, OTHER_PROFILE, "rejected")?;
        tx.execute(
            "UPDATE wiki_text_links SET context_id = (SELECT context_id FROM contexts WHERE context_kind = 'library')
             WHERE anchor_id = ?1 AND binding_no = 3",
            [ORIGINAL_ANCHOR.as_bytes()],
        )?;
        assert_linked(tx, Some(revision), &[(OTHER_PROFILE, 1)])
    }).unwrap();
}

#[test]
fn linked_profiles_uses_latest_decision_before_filtering_rejected() {
    // Nghiệm thu P-M33 theo TL: hàng từ chối mới hơn che xác nhận cũ ngay trên cùng neo.
    let (_dir, vault) = sample_vault();
    vault
        .write(DbFile::Workspace, |tx| {
            let revision = Uuid::from_u128(0x102);
            add_revision(tx, revision)?;
            bind(tx, ORIGINAL_ANCHOR, revision, 2, "relinked")?;
            assert_eq!(
                provider().linked_profiles(tx, request(Some(revision)))?,
                [LinkedProfile {
                    profile_id: OTHER_PROFILE,
                    link_count: 1
                }]
            );
            decide(tx, ORIGINAL_ANCHOR, 2, OTHER_PROFILE, "rejected")?;
            assert_linked(tx, Some(revision), &[])
        })
        .unwrap();
}

#[test]
fn linked_profiles_drops_only_the_lost_anchor() {
    // Nghiệm thu P-M33: mất một trong hai neo của Hạnh thì còn đúng một liên kết.
    let (_dir, vault) = sample_vault();
    vault
        .write(DbFile::Workspace, |tx| {
            let revision = Uuid::from_u128(0x103);
            add_revision(tx, revision)?;
            let lost = add_link(tx, revision, HANH, "confirmed")?;
            add_link(tx, revision, HANH, "confirmed")?;
            let request = request(Some(revision));
            assert_eq!(
                provider().linked_profiles(tx, request)?,
                [LinkedProfile {
                    profile_id: HANH,
                    link_count: 2
                }]
            );
            assert_eq!(anchor::mark_lost(tx, lost, OWNER, 5)?, 2);
            assert_linked(tx, Some(revision), &[(HANH, 1)])
        })
        .unwrap();
}

#[test]
fn linked_profiles_ignores_a_purged_redirect_target() {
    // Nghiệm thu P-M33: hồ sơ đích thành stub dù liên kết tới ID nguồn vẫn còn.
    let (_dir, vault) = sample_vault();
    merge_profiles(&vault, OpId::new(), OTHER_PROFILE, HANH, 4).unwrap();
    let revision = Uuid::from_u128(0x104);
    vault
        .write(DbFile::Workspace, |tx| {
            add_revision(tx, revision)?;
            bind(tx, ORIGINAL_ANCHOR, revision, 2, "relinked")?;
            assert_eq!(
                provider().linked_profiles(tx, request(Some(revision)))?,
                [LinkedProfile {
                    profile_id: HANH,
                    link_count: 1
                }]
            );
            Ok(())
        })
        .unwrap();
    let mut operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: HANH,
        reason: None,
        now: 5,
    };
    archive_profile(&vault, &operation).unwrap();
    operation.op_id = OpId::new();
    operation.now += 1;
    purge_profile(&vault, &operation).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            let link_exists = tx
                .prepare("SELECT 1 FROM wiki_text_links WHERE anchor_id = ?1")?
                .exists([ORIGINAL_ANCHOR.as_bytes()])?;
            assert!(link_exists);
            assert_linked(tx, Some(revision), &[])
        })
        .unwrap();
}

#[test]
fn linked_profiles_reports_provider_off_even_with_no_matching_links() {
    // Nghiệm thu P-M33: Doc đã biết phạm vi, Wiki tắt thì trả lỗi cả khi revision không có liên kết.
    let (_dir, vault) = sample_vault();
    set_wiki_level(&vault, ScopeTarget::Story(StoryId(STORY)), ModuleLevel::Off);
    vault
        .write(DbFile::Workspace, |tx| {
            let revision = Uuid::from_u128(0x105);
            add_revision(tx, revision)?;
            assert_eq!(
                provider()
                    .linked_profiles(tx, request(Some(revision)))
                    .unwrap_err()
                    .code,
                "contract.provider_off"
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn linked_profiles_returns_notfound_for_an_unknown_doc() {
    // Nghiệm thu P-M33 theo TL: ID Doc chưa tồn tại trả lỗi.
    let (_dir, vault) = sample_vault();
    vault
        .write(DbFile::Workspace, |tx| {
            let request = LinkedProfilesRequest {
                doc_id: EMPTY_DOC,
                revision_id: None,
            };
            assert_eq!(
                provider().linked_profiles(tx, request).unwrap_err().code,
                "notfound.object"
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn linked_profiles_returns_notfound_when_doc_scope_is_missing() {
    // Nghiệm thu P-M33 theo TL: có Doc nhưng thiếu phạm vi sở hữu cũng trả lỗi.
    let (_dir, vault) = sample_vault();
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                tx.execute(
                    "UPDATE objects SET owner_scope_id = NULL WHERE object_id = ?1",
                    [DOC.as_bytes()],
                )?,
                1
            );
            assert_eq!(
                provider()
                    .linked_profiles(tx, request(None))
                    .unwrap_err()
                    .code,
                "notfound.object"
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn linked_profiles_returns_empty_for_an_unlinked_doc_in_the_same_context() {
    // Hồi quy P-M33, xanh trên mã cũ: liên kết của Doc thứ nhất không sang Doc thứ hai.
    let (_dir, vault) = sample_vault();
    vault
        .write(DbFile::Workspace, |tx| {
            let empty = create_doc(
                tx,
                EdDocCreateReq {
                    op_id: OpId(EMPTY_DOC),
                    context_id: ContextId(CONTEXT),
                    volume_id: None,
                    title: "Chương chưa gắn".into(),
                    doc_kind: DocKind::Prose,
                    language_tag: "vi".into(),
                },
            )?;
            let linked = provider().linked_profiles(tx, request(None))?;
            assert_eq!(
                linked,
                [LinkedProfile {
                    profile_id: OTHER_PROFILE,
                    link_count: 1
                }]
            );
            assert_linked_request(
                tx,
                LinkedProfilesRequest {
                    doc_id: empty.doc_id.0,
                    revision_id: None,
                },
                &[],
            )
        })
        .unwrap();
}
