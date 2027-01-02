//! Chọn lượt tải lại, dựng lại cửa sổ hoặc hộp sự cố theo số lần lỗi trong tiến trình (P-B16, P-G51).

use lilikan_core::foundation::n6_framework::diagnostics::UiRecovery;
use tauri::Url;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Reload(u32),
    Recreate(u32),
    Dialog,
}

#[derive(Default)]
pub(super) struct WebviewRecovery {
    attempts: u32,
    browser_exited: bool,
    /// Trang kẹt không nhận `Reload()`, nên chỉ cửa sổ mới cứu được (P-G51).
    stuck: bool,
    dialog_open: bool,
    /// Lần sập hay treo chưa thành một dòng ở báo lỗi, vì trang chưa được mở lại (P-U02).
    unreported: Option<UiRecovery>,
    pub(super) replacing: bool,
    /// Trang mở ở cửa sổ thay; trống là trang đầu.
    pub(super) page: Option<Url>,
    /// Cửa sổ cũ đang thu nhỏ thì cửa sổ thay cũng thu nhỏ, không bật lên trước app khác.
    #[cfg(windows)]
    pub(super) minimized: bool,
}

impl WebviewRecovery {
    pub(super) fn failed(
        &mut self,
        browser_exited: bool,
        automatic_reloads: u32,
    ) -> Option<Action> {
        // Lượt thay cửa sổ trước không xong thì đây vẫn là lần sập cũ, đã có dòng.
        if !self.browser_exited && !self.keep_alive() {
            self.unreported = Some(UiRecovery::CrashReload);
        }
        self.browser_exited |= browser_exited;
        self.recover(automatic_reloads)
    }

    /// Trang treo: cùng bộ đếm với sập, nhưng thay cửa sổ.
    pub(super) fn hung(&mut self, automatic_reloads: u32) -> Option<Action> {
        self.stuck = true;
        if !self.keep_alive() {
            self.note_hang();
        }
        self.recover(automatic_reloads)
    }

    /// Lượt mở lại sắp chạy là do trang treo, kể cả khi tác giả tự bấm ở hộp «không phản hồi».
    pub(super) fn note_hang(&mut self) {
        self.unreported = Some(UiRecovery::UnresponsiveReload);
    }

    /// Dòng báo lỗi của lượt mở lại sắp chạy, mỗi lần sập hay treo đúng một lần.
    pub(super) fn take_unreported(&mut self) -> Option<UiRecovery> {
        self.unreported.take()
    }

    /// Tác giả tự bấm mở lại khi trang im: thay cửa sổ mà không tiêu lượt tự mở lại (P-B17).
    pub(super) fn replace_on_request(&mut self) -> Action {
        self.stuck = true;
        self.replacing = true;
        Action::Recreate(self.attempts)
    }

    /// Trang đã trả lời lúc hộp sự cố còn mở: hết kẹt, nên nút ở hộp tải lại như khi sập. Tải lại cho trang
    /// kịp lưu chữ vừa gõ, còn hủy cửa sổ thì không.
    pub(super) fn page_answered(&mut self) {
        if !self.replacing {
            self.stuck = false;
        }
    }

    /// Cửa sổ thay mở lại đúng trang đang treo.
    pub(super) fn keeps_page(&self) -> bool {
        self.stuck
    }

    fn recover(&mut self, automatic_reloads: u32) -> Option<Action> {
        if self.replacing || self.dialog_open {
            return None;
        }
        if self.attempts < automatic_reloads {
            Some(self.reload())
        } else {
            self.dialog_open = true;
            Some(Action::Dialog)
        }
    }

    pub(super) fn retry(&mut self) -> Action {
        self.dialog_open = false;
        let action = self.reload();
        // Chính trang cũ có thể là thứ gây treo, nên lượt này mở trang đầu.
        self.stuck = false;
        self.page = None;
        action
    }

    fn reload(&mut self) -> Action {
        self.attempts = self.attempts.saturating_add(1);
        if self.browser_exited || self.stuck {
            self.replacing = true;
            Action::Recreate(self.attempts)
        } else {
            Action::Reload(self.attempts)
        }
    }

    pub(super) fn replacement_finished(&mut self, succeeded: bool) {
        self.replacing = false;
        self.browser_exited = !succeeded;
        self.stuck = false;
        if succeeded {
            self.page = None;
        }
    }

    pub(super) fn keep_alive(&self) -> bool {
        self.replacing || self.dialog_open
    }
}
