//! Chọn lượt tải lại hoặc hộp sự cố theo số lần lỗi trong tiến trình (P-B16).

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Action {
    Reload(u32),
    Recreate(u32),
    Dialog,
}

#[derive(Default)]
pub(super) struct WebviewRecovery {
    attempts: u32,
    browser_exited: bool,
    dialog_open: bool,
    pub(super) replacing: bool,
}

impl WebviewRecovery {
    pub(super) fn failed(
        &mut self,
        browser_exited: bool,
        automatic_reloads: u32,
    ) -> Option<Action> {
        self.browser_exited |= browser_exited;
        if self.replacing || self.dialog_open {
            return None;
        }
        self.attempts = self.attempts.saturating_add(1);
        if self.attempts <= automatic_reloads {
            Some(self.reload())
        } else {
            self.dialog_open = true;
            Some(Action::Dialog)
        }
    }

    pub(super) fn retry(&mut self) -> Action {
        self.dialog_open = false;
        self.attempts = self.attempts.saturating_add(1);
        self.reload()
    }

    fn reload(&mut self) -> Action {
        if self.browser_exited {
            self.replacing = true;
            Action::Recreate(self.attempts)
        } else {
            Action::Reload(self.attempts)
        }
    }

    pub(super) fn replacement_finished(&mut self, succeeded: bool) {
        self.replacing = false;
        self.browser_exited = !succeeded;
    }

    pub(super) fn keep_alive(&self) -> bool {
        self.replacing || self.dialog_open
    }
}
