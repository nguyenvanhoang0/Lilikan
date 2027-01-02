//! Đọc từ chính gói đã công bố những gì cần cho bộ Markdown. Gói đã được kiểm đủ trong lượt sao lưu này.

use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::UNTITLED;
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        backup::publications::MANIFEST,
        package::{PackageFile, PackageFileKind, PackageManifest, PackageScope, StagingIo},
    },
};

/// Thư mục chứa một Doc.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Place {
    /// Thẳng trong thư mục của Truyện.
    Story,
    Volume(Uuid),
    Drafts,
}

pub(super) struct VolumeName {
    pub prefix: String,
    pub title: String,
    pub untitled: String,
}

/// Một tệp Markdown sẽ có: bản chính, bản đang viết hay bản dịch của một Doc.
#[derive(Clone)]
pub(super) struct Page {
    pub place: Place,
    pub prefix: String,
    pub name: String,
    pub suffix: String,
    pub heading: String,
    pub content_key: String,
    /// Bản phụ chưa có chữ thì không cần tệp.
    pub skip_blank: bool,
    pub working: bool,
    pub translation: bool,
}

pub(super) struct ScopeText {
    pub title: String,
    pub volumes: HashMap<Uuid, VolumeName>,
    pub pages: Vec<Page>,
    pub contents: HashMap<String, Value>,
}

pub(super) fn read(
    io: StagingIo<'_>,
    package: &Path,
    scope: PackageScope,
) -> Result<ScopeText, AppError> {
    let mut manifest = Vec::new();
    read_lines(io, &package.join(MANIFEST), |line| {
        manifest.extend_from_slice(line.as_bytes());
        Ok(())
    })?;
    let manifest: PackageManifest = serde_json::from_slice(&manifest).map_err(unreadable)?;
    let mut records = Records::default();
    for file in files_of(&manifest, PackageFileKind::Records) {
        read_lines(io, &package.join(&file.path), |line| {
            records.add(serde_json::from_str(line).map_err(unreadable)?)
        })?;
    }
    let (title, volumes, pages) = match scope {
        PackageScope::Story(story) => records.story(story)?,
        PackageScope::LibraryItem(doc) => records.standalone_draft(doc)?,
        PackageScope::Library => {
            return Err(AppError::new("internal.bug").with_detail("Library has no readable folder"));
        }
    };
    let wanted: HashSet<_> = pages.iter().map(|page| page.content_key.as_str()).collect();
    let mut contents = HashMap::new();
    for file in files_of(&manifest, PackageFileKind::Content) {
        read_lines(io, &package.join(&file.path), |line| {
            let (key, tree) = split_content(line)?;
            if wanted.contains(key.as_str()) {
                contents.insert(key, serde_json::from_str(tree).map_err(unreadable)?);
            }
            Ok(())
        })?;
    }
    if contents.len() != wanted.len() {
        return Err(AppError::new("io.unreadable").with_detail("Package is missing document text"));
    }
    Ok(ScopeText {
        title,
        volumes,
        pages,
        contents,
    })
}

fn files_of(
    manifest: &PackageManifest,
    kind: PackageFileKind,
) -> impl Iterator<Item = &PackageFile> {
    manifest
        .files
        .iter()
        .filter(move |file| file.kind == kind && file.codec.is_none())
}

fn read_lines(
    io: StagingIo<'_>,
    path: &Path,
    mut each: impl FnMut(&str) -> Result<(), AppError>,
) -> Result<(), AppError> {
    let mut reader = BufReader::new(io.run(|| File::open(path))?);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        each(&line)?;
    }
}

/// Tách vỏ của dòng blob như bộ đọc gói, để chỉ phân tích cây của bản cần xuất.
fn split_content(line: &str) -> Result<(String, &str), AppError> {
    #[derive(Deserialize)]
    struct Header {
        content_key: String,
    }
    let (header, tree) = line
        .trim()
        .strip_suffix('}')
        .and_then(|line| line.split_once(",\"tree\":"))
        .ok_or_else(|| unreadable("Invalid content record"))?;
    let header: Header = serde_json::from_str(&format!("{header}}}")).map_err(unreadable)?;
    Ok((header.content_key, tree))
}

pub(super) fn unreadable(detail: impl std::fmt::Display) -> AppError {
    AppError::new("io.unreadable").with_detail(detail.to_string())
}

type Contents = (String, HashMap<Uuid, VolumeName>, Vec<Page>);

/// Loại bản ghi dùng ở đây. Các loại khác trong gói không giữ lại.
const KINDS: [&str; 16] = [
    "story",
    "context",
    "volume",
    "chapter",
    "chapter_kind",
    "chapter_placement",
    "chapter_doc",
    "scope_setting",
    "story_received_default",
    "object",
    "doc",
    "doc_placement",
    "doc_version",
    "doc_head",
    "doc_version_tip",
    "doc_revision",
];

#[derive(Default)]
pub(super) struct Records(HashMap<String, Vec<Value>>);

impl Records {
    fn add(&mut self, record: Value) -> Result<(), AppError> {
        let kind = text(&record, "kind")?;
        if KINDS.contains(&kind) {
            let kind = kind.to_owned();
            self.0.entry(kind).or_default().push(record);
        }
        Ok(())
    }

    pub(super) fn of(&self, kind: &str) -> &[Value] {
        self.0.get(kind).map_or(&[], Vec::as_slice)
    }

    fn story(&self, story: Uuid) -> Result<Contents, AppError> {
        let title = self
            .of("story")
            .iter()
            .find(|record| id(record, "id") == Some(story))
            .map(|record| text(record, "title"))
            .ok_or_else(|| unreadable("Package has no story record"))??;
        let context = self.context(|record| {
            id(record, "scope_id") == Some(story) && record["context_kind"] == "main"
        })?;
        let archived = self.archived();
        let volumes = self.volumes(&archived)?;
        let documents = self.documents(context)?;

        let mut of_chapter = HashMap::<_, Vec<_>>::new();
        for record in self.of("chapter_doc") {
            if id(record, "context_id") == Some(context)
                && let (Some(chapter), Some(doc)) = (id(record, "chapter_id"), id(record, "doc_id"))
            {
                let position = record["sort"].as_i64().unwrap_or_default();
                let role = text(record, "role")?;
                of_chapter
                    .entry(chapter)
                    .or_default()
                    .push((position, doc, role));
            }
        }
        let volume_of: HashMap<_, _> = self
            .of("chapter_placement")
            .iter()
            .filter(|record| id(record, "context_id") == Some(context))
            .filter_map(|record| Some((id(record, "chapter_id")?, id(record, "volume_id")?)))
            .collect();

        let mut pages = Vec::new();
        for (chapter, label) in self.chapters(context)? {
            let place = volume_of
                .get(&chapter.0)
                .map_or(Place::Story, |volume| Place::Volume(*volume));
            let mut docs = of_chapter.remove(&chapter.0).unwrap_or_default();
            docs.sort_unstable();
            let heading = label.heading();
            let page = Page {
                place,
                prefix: label.prefix(),
                name: heading.clone(),
                suffix: String::new(),
                heading,
                content_key: String::new(),
                skip_blank: false,
                working: false,
                translation: false,
            };
            // Cùng cách chọn bản thảo chính với trang Truyện.
            if let Some((_, doc, _)) = docs.iter().find(|(_, _, role)| *role == "main") {
                documents.add_pages(*doc, page.clone(), &mut pages)?;
            }
            for (_, doc, _) in docs.iter().filter(|(_, _, role)| *role == "translation") {
                let record = documents.get(*doc)?;
                let own_title = text(record, "title")?;
                let mut page = Page {
                    suffix: format!(" ({})", text(record, "language_tag")?.to_uppercase()),
                    skip_blank: true,
                    translation: true,
                    ..page.clone()
                };
                if !own_title.trim().is_empty() {
                    page.heading = own_title.to_owned();
                }
                if archived.contains(doc) {
                    page.prefix = ARCHIVED_PREFIX.to_owned();
                }
                documents.add_pages(*doc, page, &mut pages)?;
            }
        }
        let mut drafts = Vec::new();
        for record in self.of("doc_placement") {
            if id(record, "context_id") == Some(context)
                && let Some(doc) = id(record, "doc_id")
            {
                drafts.push((text(record, "sort_key")?, doc));
            }
        }
        drafts.sort_unstable();
        for (_, doc) in drafts {
            // Bài của hồ sơ, ý tưởng không phải bản thảo.
            if documents.get(doc)?["doc_kind"] != "body" {
                documents.add_draft(doc, archived.contains(&doc), &mut pages)?;
            }
        }
        Ok((title.to_owned(), volumes, pages))
    }

    fn standalone_draft(&self, doc: Uuid) -> Result<Contents, AppError> {
        let context = self.context(|record| record["context_kind"] == "library")?;
        let documents = self.documents(context)?;
        let title = text(documents.get(doc)?, "title")?.to_owned();
        let mut pages = Vec::new();
        documents.add_draft(doc, self.archived().contains(&doc), &mut pages)?;
        Ok((title, HashMap::new(), pages))
    }

    fn context(&self, wanted: impl Fn(&Value) -> bool) -> Result<Uuid, AppError> {
        self.of("context")
            .iter()
            .find(|record| wanted(record))
            .and_then(|record| id(record, "id"))
            .ok_or_else(|| unreadable("Package has no main context"))
    }

    /// Gói chỉ ghi sổ đối tượng cho mục đang ở Lưu trữ và mục đã bỏ; mục vắng mặt là đang dùng.
    pub(super) fn archived(&self) -> HashSet<Uuid> {
        self.of("object")
            .iter()
            .filter(|record| record["lifecycle"] != "active")
            .filter_map(|record| id(record, "object_id"))
            .collect()
    }

    fn volumes(&self, archived: &HashSet<Uuid>) -> Result<HashMap<Uuid, VolumeName>, AppError> {
        let mut volumes = Vec::new();
        for record in self.of("volume") {
            let volume = id(record, "id").ok_or_else(|| unreadable("Invalid volume record"))?;
            volumes.push((
                text(record, "sort_key")?,
                volume,
                text(record, "title")?,
                record,
            ));
        }
        volumes.sort_unstable_by_key(|&(sort_key, volume, ..)| (sort_key, volume));
        let mut number = 0;
        Ok(volumes
            .into_iter()
            .map(|(_, volume, title, record)| {
                let (prefix, untitled) = if archived.contains(&volume) || record["detached"] == 1 {
                    (ARCHIVED_PREFIX.to_owned(), UNTITLED.to_owned())
                } else {
                    number += 1;
                    (format!("{number:02}-"), format!("Quyển {number}"))
                };
                let title = title.to_owned();
                let name = VolumeName {
                    prefix,
                    title,
                    untitled,
                };
                (volume, name)
            })
            .collect())
    }
}

/// Cùng dấu với Chương ở Lưu trữ của P-G29.
pub(super) const ARCHIVED_PREFIX: &str = "LT-";

pub(super) fn text<'a>(record: &'a Value, field: &str) -> Result<&'a str, AppError> {
    record[field]
        .as_str()
        .ok_or_else(|| unreadable(format!("Invalid package field: {field}")))
}

pub(super) fn id(record: &Value, field: &str) -> Option<Uuid> {
    Uuid::parse_str(record[field].as_str()?).ok()
}
