//! Ca chung của Bộ công cụ (phiếu P-E04). Tệp `mau-cong-cu/cfg_tools_cases.json` cũng là đáp án cho phép tính của
//! cầu mẫu giao diện, nên lõi đổi cách tính thì ca này đỏ trước.

use serde::{Deserialize, Serialize};

use super::*;
use crate::foundation::n2_library::{
    LibStoryCreateReq, LibVolumeCreateReq, create_story_fixture, ensure_library_scope,
    lib_volume_create,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseFile {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    steps: Vec<Step>,
    expect: Expected,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    target: Place,
    edit: ToolsEdit,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Place {
    Library,
    Story,
    Volume,
}

type Expected = BTreeMap<String, Outcome>;

/// Kết quả ở một phạm vi: chỉ tính năng đang bật; mức của mô-đun suy từ đó.
#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Outcome {
    features: Vec<String>,
    own_modules: Vec<String>,
    missing_dependencies: BTreeMap<String, Vec<String>>,
}

fn outcome(vault: &Vault, target: ToolsTarget) -> Outcome {
    let catalog = catalog::catalog().unwrap();
    let read = read_tools(vault, target).unwrap();
    Outcome {
        features: read
            .configuration
            .features
            .into_iter()
            .filter(|(key, entry)| {
                entry.value && catalog.contains_module(&catalog.features[key].owner)
            })
            .map(|(key, _)| key)
            .collect(),
        own_modules: read.own_modules,
        missing_dependencies: read.configuration.missing_dependencies,
    }
}

#[test]
fn shared_cases_match_the_core() {
    let file: CaseFile = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/hop-dong/mau-cong-cu/cfg_tools_cases.json"
    )))
    .unwrap();
    assert!(file.cases.len() >= 20);
    let mut wrong = BTreeMap::new();
    for case in file.cases {
        let directory = TempDir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
        let vault = Vault::open(&directory.0).unwrap();
        vault
            .write(DbFile::Workspace, |tx| ensure_library_scope(tx, 1))
            .unwrap();
        let req = LibStoryCreateReq { op_id: OpId::new() };
        let story_id = create_story_fixture(&vault, req, 2).unwrap().story_id;
        let req = LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id,
        };
        let volume_id = lib_volume_create(&vault, req, 3).unwrap().volume_id;
        let at = |place| match place {
            Place::Library => ToolsTarget::Library,
            Place::Story => ToolsTarget::Story(story_id),
            Place::Volume => ToolsTarget::Volume(volume_id),
        };
        for step in case.steps {
            let target = at(step.target);
            let req = ChangeToolsReq {
                op_id: OpId::new(),
                target,
                stamp: Some(read_tools(&vault, target).unwrap().stamp),
                action: ToolsAction::Apply { edit: step.edit },
            };
            change_tools(&vault, req, 9).unwrap();
        }
        let actual: Expected = [
            ("library", Place::Library),
            ("story", Place::Story),
            ("volume", Place::Volume),
        ]
        .into_iter()
        .map(|(name, place)| (name.to_owned(), outcome(&vault, at(place))))
        .collect();
        if actual != case.expect {
            wrong.insert(case.name, actual);
        }
    }
    // In cả kết quả của lõi để người sửa đối chiếu từng ca.
    assert!(
        wrong.is_empty(),
        "CORE RESULT\n{}",
        serde_json::to_string(&wrong).unwrap()
    );
}
