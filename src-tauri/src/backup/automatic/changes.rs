//! Phần kho vừa đổi mà tín hiệu ghi không nói là của Truyện nào (P-C47). Màn đang mở cho biết phạm vi.

use lilikan_core::foundation::n1_vault::package::PackageScope;
use uuid::Uuid;

#[derive(Default)]
pub(super) struct Changes {
    /// Truyện của màn đang mở. Rỗng khi ở màn chung, hoặc chưa biết màn.
    screen: Option<Uuid>,
    pending: Pending,
}

/// Các phạm vi có phần đổi chưa lượt sao lưu nào nhận.
#[derive(Default)]
pub(super) struct Pending {
    scopes: Vec<PackageScope>,
    /// Đổi ở màn chung: mọi Truyện và gói Toàn Thư viện đều phải so lại.
    pub(super) everything: bool,
}

impl Pending {
    pub(super) fn is_empty(&self) -> bool {
        self.scopes.is_empty() && !self.everything
    }

    /// Các phạm vi phải so, `existing` là mọi phạm vi đang có và chỉ cần khi `everything`.
    pub(super) fn into_scopes(self, existing: &[PackageScope]) -> Vec<PackageScope> {
        let mut scopes = self.scopes;
        if self.everything {
            for scope in existing {
                if !scopes.contains(scope) {
                    scopes.push(*scope);
                }
            }
        }
        scopes
    }
}

impl Changes {
    pub(super) fn enter(&mut self, story: Option<Uuid>) {
        self.screen = story;
    }

    /// Ghi nhận một lượt đổi ở màn đang mở.
    pub(super) fn note(&mut self) {
        match self.screen {
            Some(story) => self.add(PackageScope::Story(story)),
            None => self.pending.everything = true,
        }
    }

    pub(super) fn add(&mut self, scope: PackageScope) {
        if !self.pending.scopes.contains(&scope) {
            self.pending.scopes.push(scope);
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub(super) fn take(&mut self) -> Pending {
        std::mem::take(&mut self.pending)
    }

    /// Lấy ra các phạm vi có đổi nằm trong `scopes`.
    pub(super) fn take_in(&mut self, scopes: &[PackageScope]) -> Vec<PackageScope> {
        self.pending
            .scopes
            .extract_if(.., |scope| scopes.contains(scope))
            .collect()
    }

    pub(super) fn put_back(&mut self, pending: Pending) {
        self.pending.everything |= pending.everything;
        for scope in pending.scopes {
            self.add(scope);
        }
    }
}
