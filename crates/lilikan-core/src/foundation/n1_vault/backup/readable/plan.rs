//! Tên và nội dung của từng tệp, theo luật tên của Xuất Markdown (P-G29).

use std::{
    collections::{HashMap, HashSet},
    sync::atomic::AtomicBool,
};

use serde_json::Value;

use super::{
    DRAFTS, STANDALONE_DRAFTS,
    content::{Page, Place, ScopeText},
    files::{Found, Target, by_folded_name, find, is_held},
    ledger::{Entry, Shelf},
    short_title,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        backup::runner::check_cancelled,
        export::{folded, markdown::to_markdown, safe_name},
        package::PackageScope,
    },
};

pub(super) struct Plan {
    pub folder: Option<String>,
    pub targets: Vec<Target>,
    pub skipped: usize,
    pub has_working: bool,
    pub has_translation: bool,
    /// Có tệp chưa đọc được để biết là của ai: lượt sau phải xem lại.
    pub blocked: bool,
}

struct Names<'a> {
    shelf: &'a Shelf<'a>,
    /// Tên đã dùng trong lượt này hoặc thuộc phạm vi khác.
    taken: HashSet<String>,
    /// Băm Lilikan đã ghi ở từng tên của phạm vi này.
    known: HashMap<String, Vec<&'a str>>,
    /// Lần thử gần nhất của mỗi tên gốc, để nhiều Chương chưa tên không dò lại từ đầu.
    copies: HashMap<String, usize>,
    blocked: bool,
}

impl Plan {
    /// Đặt tên cho mọi tệp của phạm vi. `entry` là những gì lượt trước đã ghi; tệp kê không còn giữ nó.
    pub fn new(
        shelf: &Shelf<'_>,
        entry: &Entry,
        text: ScopeText,
        cancel: &AtomicBool,
    ) -> Result<Self, AppError> {
        let others = &shelf.ledger.entries;
        let mut names = Names {
            shelf,
            taken: others
                .iter()
                .flat_map(|other| other.files.keys())
                .map(|path| folded(path))
                .collect(),
            known: by_folded_name(&entry.files),
            copies: HashMap::new(),
            blocked: false,
        };
        let is_story = matches!(entry.scope, PackageScope::Story(_));
        let home = if is_story {
            let mut used: HashSet<_> = others
                .iter()
                .filter_map(|other| other.folder.as_deref())
                .map(folded)
                .collect();
            used.insert(folded(STANDALONE_DRAFTS));
            names.folder("", "", &text.title, "Truyện chưa đặt tên", &mut used)
        } else {
            names.folder("", "", STANDALONE_DRAFTS, "", &mut HashSet::new())
        };
        let home = match home {
            Ok(home) => Some(home),
            // Không còn chỗ cho cả thư mục này: mọi tệp đều bị bỏ, và được đếm như từng tệp quá dài.
            Err(error) if error.code == "input.too_large" => None,
            Err(error) => return Err(error),
        };
        let mut plan = Self {
            folder: home.clone().filter(|_| is_story),
            targets: Vec::new(),
            skipped: 0,
            has_working: false,
            has_translation: false,
            blocked: false,
        };
        let mut folders = HashMap::new();
        let mut used = HashSet::new();
        for page in &text.pages {
            check_cancelled(cancel)?;
            let content = text.contents.get(&page.content_key).ok_or_else(|| {
                AppError::new("internal.bug").with_detail("Readable page has no content")
            })?;
            if page.skip_blank && !has_text(content) {
                continue;
            }
            let Some(home) = &home else {
                plan.skipped += 1;
                continue;
            };
            let folder = match folders.get(&page.place) {
                Some(folder) => Ok(Clone::clone(folder)),
                None => match page.place {
                    _ if !is_story => Ok(home.clone()),
                    Place::Story => Ok(home.clone()),
                    Place::Drafts => names.folder(home, "", DRAFTS, "", &mut used),
                    Place::Volume(id) => match text.volumes.get(&id) {
                        Some(volume) => names.folder(
                            home,
                            &volume.prefix,
                            &volume.title,
                            &volume.untitled,
                            &mut used,
                        ),
                        None => Ok(home.clone()),
                    },
                }
                .inspect(|folder| {
                    folders.insert(page.place, folder.clone());
                }),
            };
            let bytes = to_markdown(&page.heading, content.clone())?.into_bytes();
            match folder.and_then(|folder| names.file(&folder, page, bytes)) {
                Ok(target) => {
                    plan.targets.push(target);
                    plan.has_working |= page.working;
                    plan.has_translation |= page.translation;
                }
                // Nơi lưu quá sâu: bỏ riêng tệp này, «Đọc trước» nói rõ.
                Err(error) if error.code == "input.too_large" => plan.skipped += 1,
                Err(error) => return Err(error),
            }
        }
        plan.blocked = names.blocked;
        Ok(plan)
    }
}

impl Names<'_> {
    fn folder(
        &self,
        parent: &str,
        prefix: &str,
        title: &str,
        untitled: &str,
        used: &mut HashSet<String>,
    ) -> Result<String, AppError> {
        let directory = self.shelf.directory.join(parent);
        let title = short_title(title);
        for copy in 1.. {
            let name = safe_name(&directory, prefix, &title, &copy_mark(copy), untitled)?;
            if used.contains(&folded(&name)) {
                continue;
            }
            if matches!(
                find(self.shelf.io, &directory.join(&name))?,
                Found::Missing | Found::Directory
            ) {
                used.insert(folded(&name));
                return Ok(join(parent, &name));
            }
        }
        Err(AppError::new("conflict.state").with_detail("No free folder name"))
    }

    fn file(&mut self, folder: &str, page: &Page, bytes: Vec<u8>) -> Result<Target, AppError> {
        let directory = self.shelf.directory.join(folder);
        let name = |copy| {
            let ending = format!("{}{}.md", page.suffix, copy_mark(copy));
            safe_name(&directory, &page.prefix, &page.name, &ending, "Chương")
                .map(|name| join(folder, &name))
        };
        let mut target = Target::new(name(1)?, bytes);
        let first = folded(&target.path);
        let mut copy = self.copies.get(&first).copied().unwrap_or(1);
        if copy > 1 {
            target.path = name(copy)?;
        }
        while !self.is_free(&target)? {
            copy += 1;
            target.path = name(copy)?;
        }
        self.taken.insert(folded(&target.path));
        self.copies.insert(first, copy);
        Ok(target)
    }

    /// Tên còn trống, là tệp Lilikan đã ghi mà chưa ai sửa, hoặc đã có đúng nội dung này.
    fn is_free(&mut self, target: &Target) -> Result<bool, AppError> {
        let name = folded(&target.path);
        if self.taken.contains(&name) {
            return Ok(false);
        }
        let known = self.known.get(&name);
        match find(self.shelf.io, &self.shelf.directory.join(&target.path)) {
            Ok(Found::Missing) => Ok(true),
            Ok(Found::File(hash)) => Ok(
                hash == target.hash || known.is_some_and(|known| known.contains(&hash.as_str()))
            ),
            Ok(_) => Ok(false),
            // Chưa đọc được thì giữ chỗ cho tệp mình từng ghi, còn lại coi là của tác giả.
            Err(error) if is_held(&error) => {
                self.blocked = true;
                Ok(known.is_some())
            }
            Err(error) => Err(error),
        }
    }
}

fn copy_mark(copy: usize) -> String {
    if copy > 1 {
        format!(" ({copy})")
    } else {
        String::new()
    }
}

fn join(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}

fn has_text(node: &Value) -> bool {
    node["text"]
        .as_str()
        .is_some_and(|text| !text.trim().is_empty())
        || node["content"]
            .as_array()
            .is_some_and(|children| children.iter().any(has_text))
}
