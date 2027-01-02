//! Con của cảnh và của Truyện mà máy có còn gói thì không. Giờ của cảnh đi theo cảnh, mốc gốc đi
//! theo Truyện. Dòng thời gian không kể: sự kiện và giờ ở máy còn trỏ tới nó.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::Result,
    SCENE_PARENT, STORY_PARENT,
    records::{ORIGIN, SCENE_TIME},
    storage::{id, list},
};
use crate::foundation::n1_vault::import::ImportParent;

pub(super) enum Extra {
    SceneTime { context: Uuid, scene: Uuid },
    Origin { story: Uuid },
}

impl Extra {
    pub(super) fn parent(&self) -> ImportParent {
        match self {
            Self::SceneTime { scene, .. } => (SCENE_PARENT.1, *scene),
            Self::Origin { story } => (STORY_PARENT.1, *story),
        }
    }
}

pub(super) fn find(
    db: &Connection,
    parents: &BTreeMap<Uuid, &str>,
    records: &[Value],
) -> Result<Vec<Extra>> {
    let field = |record: &Value, name: &str| {
        let text = record[name].as_str()?;
        Uuid::parse_str(text).ok()
    };
    let mut times = BTreeSet::new();
    let mut origins = BTreeSet::new();
    for record in records {
        if record["kind"] == SCENE_TIME {
            times.extend(field(record, "context_id").zip(field(record, SCENE_PARENT.0)));
        } else if record["kind"] == ORIGIN {
            origins.extend(field(record, STORY_PARENT.0));
        }
    }
    let asked = |id: &Uuid, kind: &str| parents.get(id) == Some(&kind);
    let stored = list(
        db,
        "SELECT context_id,scene_id FROM cal_scene_times ORDER BY scene_id,context_id",
        [],
        |r| Ok((id(r, "context_id")?, id(r, "scene_id")?)),
    )?;
    let scenes = stored
        .into_iter()
        .filter(|key| asked(&key.1, SCENE_PARENT.1) && !times.contains(key))
        .map(|(context, scene)| Extra::SceneTime { context, scene });
    let stories = list(
        db,
        "SELECT story_id FROM cal_story_origins ORDER BY story_id",
        [],
        |r| id(r, "story_id"),
    )?
    .into_iter()
    .filter(|story| asked(story, STORY_PARENT.1) && !origins.contains(story))
    .map(|story| Extra::Origin { story });
    Ok(scenes.chain(stories).collect())
}

/// Bỏ mọi phần `find` trả. Trả các cha đã đổi.
pub(super) fn drop(
    tx: &Transaction<'_>,
    parents: &BTreeMap<Uuid, &str>,
    records: &[Value],
) -> Result<BTreeSet<ImportParent>> {
    let mut changed = BTreeSet::new();
    for extra in find(tx, parents, records)? {
        let rows = match &extra {
            Extra::SceneTime { context, scene } => tx.execute(
                "DELETE FROM cal_scene_times WHERE context_id=? AND scene_id=?",
                params![context.as_bytes(), scene.as_bytes()],
            )?,
            Extra::Origin { story } => tx.execute(
                "DELETE FROM cal_story_origins WHERE story_id=?",
                [story.as_bytes()],
            )?,
        };
        if rows != 0 {
            changed.insert(extra.parent());
        }
    }
    Ok(changed)
}
