//! Nghiệm thu P-M88 ca 1, 2: một lượt nhập có cả hồ sơ Wiki lẫn ý tưởng khác nhau.
use lilikan_core::modules::{
    m01_idea::{CreateIdea, IdeaPackageCodec, create_idea},
    m02_wiki::{WikiPackageCodec, WikiProfileRecord, load_wiki_profile},
};

use super::*;

const HANH: Uuid = Uuid::from_u128(21);

fn edit(fixture: &Fixture, idea: Uuid, summary: &str, title: &str, now: i64) {
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE wiki_profiles SET summary = ?2, updated_utc_ms = ?3 WHERE profile_id = ?1",
                params![HANH.as_bytes(), summary, now],
            )?;
            tx.execute(
                "UPDATE ideas SET title = ?2, updated_utc_ms = ?3 WHERE idea_id = ?1",
                params![idea.as_bytes(), title, now],
            )?;
            Ok(())
        })
        .unwrap();
}

fn texts(fixture: &Fixture) -> (String, String) {
    fixture.read(|db| {
        db.query_row(
            "SELECT (SELECT summary FROM wiki_profiles), (SELECT title FROM ideas)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    })
}

#[test]
fn takes_or_keeps_a_profile_and_an_idea_together() {
    let there = Fixture::new();
    let story = there.story();
    let record = json!({
        "kind": "wiki_profile", "codec_version": 1, "id": HANH, "owner_scope_id": story.0,
        "profile_type": "character", "title": "Hạnh", "created_utc_ms": 1, "updated_utc_ms": 1,
    });
    there
        .vault
        .write(DbFile::Workspace, |tx| {
            load_wiki_profile(tx, &WikiProfileRecord::from_package_record(&record)?)
        })
        .unwrap();
    let request = CreateIdea {
        op_id: OpId::new(),
        scope_id: story.0,
        title: Some("Lá thư trong mái chèo"),
        body: "Lá thư được giấu trong mái chèo.",
    };
    let idea = create_idea(&there.vault, request, 2).unwrap();
    let (mut codecs, mut readers) = (CodecRegistry::default(), RestoreCodecRegistry::default());
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    readers.register(&IdeaPackageCodec).unwrap();
    readers.register(&WikiPackageCodec).unwrap();
    let base = there.package(story, &codecs);
    edit(
        &there,
        idea,
        "Cô giáo làng",
        "Lá thư giấu trong mái chèo",
        9,
    );
    let path = there.package(story, &codecs);

    for (choice, expected) in [
        (None, ("Cô bán hàng", "Lá thư")),
        (Some("keep_local"), ("Cô bán hàng", "Lá thư")),
        (
            Some("take_incoming"),
            ("Cô giáo làng", "Lá thư giấu trong mái chèo"),
        ),
    ] {
        let here = Fixture::from_package_with(&base, Uuid::new_v4(), &readers).unwrap();
        edit(&here, idea, "Cô bán hàng", "Lá thư", 8);
        let preview = vault_import_preview(&here.vault, &path, &codecs, &readers).unwrap();
        assert_eq!(preview.items.len(), 2);
        assert!(preview.items.iter().all(|item| item.take_incoming_allowed));
        let decisions: Vec<_> = choice
            .into_iter()
            .flat_map(|choice| [(HANH, choice), (idea, choice)])
            .collect();
        let result = here.import_with_owner(&path, &readers, &decisions, false);
        if choice.is_none() {
            assert_eq!(result.unwrap_err().code, "conflict.state");
        } else {
            let receipt = result.unwrap().status.receipt.unwrap();
            assert_eq!(receipt["unresolved_items"], json!([]));
        }
        // Mở lại kho rồi mới đọc.
        let Fixture { vault, root } = here;
        let folder = root.0.join("workspace");
        drop(vault);
        let here = Fixture {
            vault: Vault::open(folder).unwrap(),
            root,
        };
        let (summary, title) = texts(&here);
        assert_eq!((summary.as_str(), title.as_str()), expected, "{choice:?}");
    }
}
