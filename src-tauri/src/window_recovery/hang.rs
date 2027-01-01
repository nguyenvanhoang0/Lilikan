//! Giao diện treo: hỏi, chờ, hỏi thêm một lượt rồi mới tự mở lại (P-G42) ở cửa sổ mới (P-G51).
//!
//! Dùng chung tin hỏi và tin trả lời với `activation.rs`, nhưng không đưa cửa sổ lên và không mở hộp:
//! WebView2 chỉ nói trang không phản hồi, trang đang bận vẫn trả lời khi rảnh.

use std::{
    thread,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Emitter, EventTarget, Listener, Manager, Runtime};

use super::{
    ClosePhase, Lifecycle, MAIN_WINDOW, WindowRecovery,
    activation::{ACKNOWLEDGEMENT, QUERY, READY},
    perform_webview_action, webview,
};
use crate::state::AppState;

/// Một câu hỏi đã gửi và lúc phải xem lại.
#[derive(Clone, Copy, Debug)]
pub(super) struct Question {
    id: u32,
    deadline: Instant,
}

/// Đợt treo đang mở: từ sự kiện đầu của WebView2 tới khi trang trả lời hoặc được mở lại.
#[derive(Clone, Copy)]
struct Episode {
    question: Question,
    last: bool,
}

#[derive(Default)]
pub(super) struct Hang(Option<Episode>);

impl Hang {
    /// Trang còn sống, đã được mở lại hoặc đang đóng: các mốc hẹn cũ hết hiệu lực.
    pub(super) fn close(&mut self) {
        self.0 = None;
    }

    #[cfg(all(test, windows))]
    pub(super) fn is_open(&self) -> bool {
        self.0.is_some()
    }
}

/// Việc phải làm khi tới hạn của một câu hỏi.
#[derive(Debug)]
pub(super) enum Step {
    Ask(Question),
    Recover(webview::Action),
}

impl Lifecycle {
    // Đang đóng, đang có hộp hoặc đang dựng lại thì đường khác lo, kể cả trạng thái đang lưu để đóng.
    fn can_judge_hang(&self) -> bool {
        !self.exiting
            && !self.webview.keep_alive()
            && !self.activation.dialog_open()
            && !self.close.is_some_and(|attempt| {
                matches!(
                    attempt.phase,
                    ClosePhase::Waiting | ClosePhase::Acknowledged | ClosePhase::Finished
                )
            })
    }

    /// WebView2 báo không phản hồi, lặp lại vài giây một lần. Chỉ sự kiện đầu của một đợt mở câu hỏi.
    pub(super) fn hang_reported(&mut self, now: Instant, limit: Duration) -> Option<Question> {
        if self.hang.0.is_some() || !self.can_judge_hang() {
            return None;
        }
        Some(self.ask(now + limit, false))
    }

    fn ask(&mut self, deadline: Instant, last: bool) -> Question {
        let question = Question {
            id: self.activation.next_id(),
            deadline,
        };
        self.hang.0 = Some(Episode { question, last });
        question
    }

    /// Tới hạn mà chưa một lần trả lời: hỏi thêm một lượt, vì máy có thể vừa ngủ dậy; vẫn im thì mở lại.
    pub(super) fn hang_expired(
        &mut self,
        id: u32,
        now: Instant,
        grace: Duration,
        automatic_reloads: u32,
    ) -> Option<Step> {
        let episode = self
            .hang
            .0
            .filter(|episode| episode.question.id == id && now >= episode.question.deadline)?;
        if !self.can_judge_hang() {
            self.hang.close();
            return None;
        }
        if !episode.last {
            return Some(Step::Ask(self.ask(now + grace, true)));
        }
        self.page_hung(automatic_reloads).map(Step::Recover)
    }
}

/// Mọi câu trả lời, và cả lúc trang vừa sẵn sàng nghe, đều chứng tỏ trang còn sống.
pub(super) fn listen<R: Runtime>(app: &AppHandle<R>) {
    for event in [ACKNOWLEDGEMENT, READY] {
        let handle = app.clone();
        app.listen(event, move |_| {
            if let Ok(mut state) = handle.state::<WindowRecovery>().lifecycle.lock() {
                state.hang.close();
                state.webview.page_answered();
            }
        });
    }
}

/// Xử lý sự kiện «không phản hồi» của WebView2.
pub(crate) fn webview_unresponsive<R: Runtime>(
    app: &AppHandle<R>,
    perform: impl FnOnce(&AppHandle<R>, webview::Action) + Send + 'static,
) {
    let recovery = app.state::<WindowRecovery>();
    let question = recovery
        .lifecycle
        .lock()
        .ok()
        .and_then(|mut state| state.hang_reported(Instant::now(), recovery.hang_limit));
    if let Some(question) = question {
        ask(app, question, perform);
    }
}

fn ask<R: Runtime>(
    app: &AppHandle<R>,
    question: Question,
    perform: impl FnOnce(&AppHandle<R>, webview::Action) + Send + 'static,
) {
    let _ = app.emit_to(EventTarget::window(MAIN_WINDOW), QUERY, question.id);
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(question.deadline.saturating_duration_since(Instant::now()));
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || check(&handle, question.id, perform));
    });
}

fn check<R: Runtime>(
    app: &AppHandle<R>,
    id: u32,
    perform: impl FnOnce(&AppHandle<R>, webview::Action) + Send + 'static,
) {
    let recovery = app.state::<WindowRecovery>();
    let step = recovery.lifecycle.lock().ok().and_then(|mut state| {
        state.hang_expired(
            id,
            Instant::now(),
            recovery.activation_timeout,
            recovery.automatic_reloads,
        )
    });
    match step {
        Some(Step::Ask(question)) => ask(app, question, perform),
        Some(Step::Recover(action)) => {
            if !matches!(action, webview::Action::Dialog) {
                app.state::<AppState>().report_unresponsive_reload();
            }
            perform_webview_action(app, action, perform);
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{super::CloseResult, *};
    use webview::Action;

    const LIMIT: Duration = Duration::from_secs(30);
    const GRACE: Duration = Duration::from_secs(3);
    const MS: Duration = Duration::from_millis(1);

    fn expire(state: &mut Lifecycle, question: Question, now: Instant) -> Option<Step> {
        state.hang_expired(question.id, now, GRACE, 2)
    }

    fn asked_again(state: &mut Lifecycle, first: Question) -> Question {
        let Some(Step::Ask(second)) = expire(state, first, first.deadline) else {
            panic!("expected one more question");
        };
        second
    }

    // Một đợt treo trọn vẹn, trả về việc phải làm.
    fn hang_once(state: &mut Lifecycle, start: Instant) -> Action {
        let first = state.hang_reported(start, LIMIT).unwrap();
        let second = asked_again(state, first);
        match expire(state, second, second.deadline) {
            Some(Step::Recover(action)) => action,
            step => panic!("expected a recovery, got {step:?}"),
        }
    }

    // Nghiệm thu P-G42 ca 9: bận 5 hay 20 giây rồi trả lời thì khép đợt, mốc hẹn cũ không làm gì.
    #[test]
    fn g42_a_busy_page_that_answers_is_left_alone() {
        for busy in [5, 20] {
            let mut state = Lifecycle::default();
            let start = Instant::now();
            let first = state.hang_reported(start, LIMIT).unwrap();
            state.hang.close();
            assert!(expire(&mut state, first, first.deadline).is_none());
            // Lần treo sau là đợt mới, có đủ hạn riêng.
            let later = start + Duration::from_secs(busy);
            let next = state.hang_reported(later, LIMIT).unwrap();
            assert_ne!(next.id, first.id);
            assert_eq!(next.deadline, later + LIMIT);
            assert_eq!(state.reloaded, 0);
        }
    }

    // Nghiệm thu P-G42 ca 10: giây 30 hỏi thêm, giây 33 mới mở lại; máy ngủ dậy trả lời được ở lượt thêm.
    #[test]
    fn g42_silence_reloads_only_after_one_more_question() {
        for answers in [false, true] {
            let mut state = Lifecycle::default();
            let start = Instant::now();
            let first = state.hang_reported(start, LIMIT).unwrap();
            assert!(expire(&mut state, first, first.deadline - MS).is_none());
            let woke = start + LIMIT * 20;
            let Some(Step::Ask(second)) = expire(&mut state, first, woke) else {
                panic!("expected one more question");
            };
            assert_ne!(second.id, first.id);
            assert_eq!(second.deadline, woke + GRACE);
            assert!(expire(&mut state, first, second.deadline).is_none());
            assert!(expire(&mut state, second, second.deadline - MS).is_none());
            if answers {
                state.hang.close();
            }
            let step = expire(&mut state, second, second.deadline);
            if answers {
                assert!(step.is_none());
            } else {
                assert!(matches!(step, Some(Step::Recover(Action::Recreate(1)))));
                assert!(expire(&mut state, second, second.deadline).is_none());
            }
        }
    }

    // Nghiệm thu P-G42 ca 11, 13, bất biến 4: treo và sập dùng chung bộ đếm, không đặt lại giữa chừng.
    #[test]
    fn g42_hangs_share_the_crash_counter() {
        let mut state = Lifecycle::default();
        let start = Instant::now();
        assert_eq!(hang_once(&mut state, start), Action::Recreate(1));
        state.webview.replacement_finished(true);
        // Dùng bình thường nhiều giờ, có trả lời câu hỏi khác.
        state.hang.close();
        assert_eq!(state.webview_failed(false, 2), Some(Action::Reload(2)));
        let later = start + LIMIT * 500;
        assert_eq!(hang_once(&mut state, later), Action::Dialog);
        assert!(state.hang_reported(later + LIMIT * 2, LIMIT).is_none());
        assert_eq!(state.webview.retry(), Action::Recreate(3));
    }

    // Nghiệm thu P-G51 ca 2, 4: treo thì giữ trang đang mở; nút ở hộp sự cố mở trang đầu.
    #[test]
    fn g51_only_the_automatic_attempts_keep_the_page() {
        let mut state = Lifecycle::default();
        let start = Instant::now();
        let page = tauri::Url::parse("http://tauri.localhost/#/studio/a/b").unwrap();
        for attempt in [1, 2] {
            assert_eq!(hang_once(&mut state, start), Action::Recreate(attempt));
            assert!(state.webview.keeps_page());
            state.webview.page = Some(page.clone());
            // Đang thay cửa sổ: sự kiện của trang cũ không thành một lượt nữa.
            assert!(state.hang_reported(start, LIMIT).is_none());
            assert_eq!(state.webview_failed(false, 2), None);
            state.webview.replacement_finished(true);
            assert!(!state.webview.keeps_page());
            assert_eq!(state.webview.page, None);
        }
        assert_eq!(hang_once(&mut state, start), Action::Dialog);
        state.webview.page = Some(page);
        assert_eq!(state.webview.retry(), Action::Recreate(3));
        assert!(!state.webview.keeps_page());
        assert_eq!(state.webview.page, None);
        assert!(state.webview.keep_alive());
    }

    // Bất biến 1: trang hồi lại khi hộp sự cố còn mở thì nút ở hộp tải lại, để trang kịp lưu chữ vừa gõ.
    #[test]
    fn g51_a_page_that_recovers_behind_the_incident_window_is_reloaded() {
        let mut state = Lifecycle::default();
        for _ in 0..2 {
            hang_once(&mut state, Instant::now());
            // Câu trả lời muộn của trang cũ không hủy lượt thay cửa sổ đang chạy.
            state.webview.page_answered();
            assert!(state.webview.keeps_page());
            state.webview.replacement_finished(true);
        }
        assert_eq!(hang_once(&mut state, Instant::now()), Action::Dialog);
        state.webview.page_answered();
        assert_eq!(state.webview.retry(), Action::Reload(3));
    }

    // Trang treo rồi sập sau khi đã thay cửa sổ: sập vẫn tải lại như P-B16.
    #[test]
    fn g51_a_crash_after_a_replacement_still_reloads() {
        let mut state = Lifecycle::default();
        assert_eq!(hang_once(&mut state, Instant::now()), Action::Recreate(1));
        state.webview.replacement_finished(true);
        assert_eq!(state.webview_failed(false, 2), Some(Action::Reload(2)));
    }

    // Dựng cửa sổ thay không được: lượt thử kế vẫn mở trang đã đọc.
    #[test]
    fn g51_a_failed_replacement_keeps_the_page_for_the_next_attempt() {
        let mut state = Lifecycle::default();
        let page = tauri::Url::parse("http://tauri.localhost/#/search").unwrap();
        hang_once(&mut state, Instant::now());
        state.webview.page = Some(page.clone());
        state.webview.replacement_finished(false);
        assert_eq!(state.webview_failed(true, 2), Some(Action::Recreate(2)));
        assert_eq!(state.webview.page, Some(page));
    }

    // Nghiệm thu P-G42 ca 12: sự kiện lặp trong một đợt không mở thêm câu hỏi hay dời hạn.
    #[test]
    fn g42_repeated_events_belong_to_one_episode() {
        let mut state = Lifecycle::default();
        let start = Instant::now();
        let first = state.hang_reported(start, LIMIT).unwrap();
        for seconds in [5, 10, 29] {
            let now = start + Duration::from_secs(seconds);
            assert!(state.hang_reported(now, LIMIT).is_none());
        }
        let second = asked_again(&mut state, first);
        assert!(state.hang_reported(second.deadline, LIMIT).is_none());
    }

    // Nghiệm thu P-G42 ca 12: đang đóng ở pha nào cũng bỏ qua, và trạng thái đóng còn nguyên.
    #[test]
    fn g42_closing_ignores_hangs_and_keeps_its_state() {
        let ms = Duration::from_millis;
        for phase in [
            ClosePhase::Waiting,
            ClosePhase::Acknowledged,
            ClosePhase::Finished,
            ClosePhase::Cancelled,
        ] {
            let mut state = Lifecycle::default();
            let start = Instant::now();
            let first = state.hang_reported(start, LIMIT).unwrap();
            let close = state.request_close(ms(0), ms(3000)).unwrap();
            if phase != ClosePhase::Waiting {
                assert!(state.acknowledge(close.id, ms(40)));
            }
            if phase == ClosePhase::Cancelled {
                state.cancel(close.id);
            }
            if phase == ClosePhase::Finished {
                assert!(state.finish(CloseResult {
                    id: close.id,
                    discard: false
                }));
            }
            let step = expire(&mut state, first, first.deadline);
            // Tác giả đã thôi đóng thì cửa sổ ở lại, treo vẫn phải được xử lý.
            assert_eq!(step.is_some(), phase == ClosePhase::Cancelled);
            if phase != ClosePhase::Cancelled {
                assert!(state.hang_reported(first.deadline, LIMIT).is_none());
            }
            assert!(state.close.is_some_and(|close| close.phase == phase));
            assert_eq!(state.reloaded, 0);
        }
        let mut state = Lifecycle {
            exiting: true,
            ..Lifecycle::default()
        };
        assert!(state.hang_reported(Instant::now(), LIMIT).is_none());
    }

    // Nghiệm thu P-G42 ca 12: hộp «không phản hồi» của P-B17 đang mở thì không mở hộp hay tải lại nữa.
    #[test]
    fn g42_the_activation_dialog_keeps_the_decision() {
        let mut state = Lifecycle::default();
        let start = Instant::now();
        let first = state.hang_reported(start, LIMIT).unwrap();
        state.activation.show_dialog_for_test(start, GRACE);
        assert!(expire(&mut state, first, first.deadline).is_none());
        assert!(state.hang_reported(first.deadline, LIMIT).is_none());
        state.activation.clear();
        assert!(state.hang_reported(first.deadline, LIMIT).is_some());
    }

    // Trang sập giữa đợt treo: đường sập đã tải lại, mốc hẹn của đợt cũ không tải lại lần nữa.
    #[test]
    fn g42_a_crash_ends_the_episode() {
        let mut state = Lifecycle::default();
        let first = state.hang_reported(Instant::now(), LIMIT).unwrap();
        assert_eq!(state.webview_failed(false, 2), Some(Action::Reload(1)));
        assert!(expire(&mut state, first, first.deadline).is_none());
    }
}
