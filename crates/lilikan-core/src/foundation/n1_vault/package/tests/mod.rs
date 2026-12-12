use std::{
    fs,
    path::{Path, PathBuf},
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    common::error::AppError,
    foundation::n1_vault::storage::{DbFile, Vault},
};
use fixture::{DRAFT, Fixture, STORY};

mod fixture;

use super::{
    CaptureRequest, CodecRegistry, ModuleRecords, Observer as Observe, PackageCodec,
    PackageFileKind, PackageScope as Scope, PackageSelection, Phase, batches::write_batches,
    holds::active_holds, manifest::limits, with_unheld_asset,
};

struct Capture<'a> {
    fixture: &'a Fixture,
    scope: Scope,
    job: Uuid,
    wiki: bool,
}

impl<'a> Capture<'a> {
    fn new(fixture: &'a Fixture, scope: Scope) -> Self {
        Self {
            fixture,
            scope,
            job: Uuid::new_v4(),
            wiki: false,
        }
    }

    fn stage(&self) -> PathBuf {
        self.fixture.destination.join(format!(".tmp-{}", self.job))
    }
}

#[derive(Debug)]
struct Opened {
    records: Vec<Value>,
    unsupported: Vec<String>,
}

fn capture(req: &Capture<'_>, observe: &mut Observe<'_>) -> Result<PathBuf, AppError> {
    let mut codecs = CodecRegistry::default();
    if req.wiki {
        codecs.register(&Wiki)?;
    }
    let result = super::capture(
        &req.fixture.vault,
        &CaptureRequest {
            job_id: req.job,
            destination: &req.fixture.destination,
            config_version: 1,
            policy_version: 1,
            scope: req.scope,
        },
        &codecs,
        observe,
    )?;
    Ok(result.directory)
}

fn open_package(path: &Path) -> Result<Opened, AppError> {
    let verified = super::open_package(path, &CodecRegistry::default())?;
    Ok(Opened {
        records: verified.records,
        unsupported: verified.unsupported_codecs,
    })
}

fn asset_held(vault: &Vault, hash: &str) -> bool {
    with_unheld_asset(vault, hash, || Ok(())).unwrap().is_none()
}

fn write_batch_fixture(directory: &Path, rows: Vec<Value>) -> Vec<usize> {
    let files = write_batches(
        directory,
        "records/core",
        None,
        PackageFileKind::Records,
        rows.into_iter().map(Ok),
        limits().unwrap(),
        &mut |_| Ok(()),
    )
    .unwrap();
    files
        .into_iter()
        .map(|file| {
            let bytes = fs::read(directory.join(file.path)).unwrap();
            assert_eq!(bytes.len() as u64, file.bytes);
            assert_eq!(format!("{:x}", Sha256::digest(&bytes)), file.sha256);
            std::str::from_utf8(&bytes).unwrap().lines().count()
        })
        .collect()
}

struct Wiki;

impl PackageCodec for Wiki {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(
        &self,
        conn: &rusqlite::Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut statement = conn.prepare(
            "SELECT profile_id,owner_scope_id,title FROM wiki_profiles JOIN objects ON object_id=profile_id
             ORDER BY profile_id",
        )?;
        let mut records = Vec::new();
        for row in statement.query_map([], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                Uuid::from_bytes(row.get(1)?),
                row.get::<_, String>(2)?,
            ))
        })? {
            let (id, scope, title) = row?;
            if selection.contains_scope(scope) || selection.contains_object(id) {
                records.push(json!({"kind":"wiki_profile","codec_version":1,"id":id,"owner_scope_id":scope,"title":title}));
            }
        }
        Ok(ModuleRecords {
            records,
            ..ModuleRecords::default()
        })
    }
}

fn load_manifest(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path.join("manifest.json")).unwrap()).unwrap()
}

fn files(path: &Path) -> Vec<String> {
    fn collect(base: &Path, directory: &Path, entries: &mut Vec<String>) {
        for entry in fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                collect(base, &path, entries);
            } else {
                entries.push(
                    path.strip_prefix(base)
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut entries = Vec::new();
    collect(path, path, &mut entries);
    entries.sort();
    entries
}

fn generations(fixture: &Fixture) -> Vec<String> {
    fs::read_dir(&fixture.destination)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with(".tmp-"))
        .collect()
}

fn success(path: &Path, fixture: &Fixture) {
    let manifest = load_manifest(path);
    assert_eq!(manifest["snapshot_commit_seq"], 41);
    let assets: Vec<_> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["kind"] == "asset")
        .collect();
    assert_eq!(assets.len(), 3);
    for asset in assets {
        let hash = asset["sha256"].as_str().unwrap();
        assert!(fixture.hashes.iter().any(|expected| expected == hash));
        let bytes = fs::read(path.join(asset["path"].as_str().unwrap())).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), hash);
        assert_eq!(asset["bytes"], bytes.len());
    }
    assert_eq!(active_holds(&fixture.vault), 0);
    assert_eq!(generations(fixture), ["40"]);
}

mod capture_cases;
mod format_cases;
