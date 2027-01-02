//! Nghiệm thu P-G31 qua IPC: cất cả một Truyện rồi lấy lại nguyên vẹn, và quét mọi lệnh đọc khi Truyện ở Lưu trữ.
use std::collections::BTreeSet;

use super::*;

mod contents;
mod lifecycle;
mod queries;

/// Truyện có đủ loại dữ liệu, cạnh một Truyện khác và Thư viện có mục Dùng chung.
struct Shelf {
    case: Case,
    other: Value,
    library_context: Value,
    draft: Value,
    idea: Value,
    shared_idea: Value,
    profiles: [Value; 2],
    shared_profile: Value,
}

impl Shelf {
    fn new() -> Self {
        let case = Case::new();
        let app = &case.app;
        let (story, context) = (json!(case.story), json!(case.context));
        for (module, level) in [
            ("m01_idea", "adv"),
            ("m02_wiki", "adv"),
            ("m03_rel", "adv"),
            ("m04_tl", "adv"),
            ("m05_cal", "adv"),
            ("m06_prop", "adv"),
            ("m07_moc", "adv"),
            ("m08_journey", "adv"),
            ("m09_pub", "adv"),
            ("m10_tr", "adv"),
        ] {
            let library = app.call("lib_shelf_list", json!({}))["library_id"].clone();
            for target in [
                json!({"kind":"library","id":library}),
                json!({"kind":"story","id":story}),
            ] {
                // Hành trình viết chỉ có công tắc ở Thư viện (P-F62 hàng 9b).
                if module == "m08_journey" && target["kind"] == "story" {
                    continue;
                }
                let request = json!({"op_id":op(),"target":target,
                    "change":{"kind":"module","module_code":module,"level":level}});
                let request = serde_json::from_value(request).unwrap();
                cfg_module_set(&case.vault(), request, 1).unwrap();
            }
        }
        let made = |cmd: &str, mut req: Value, key: &str| {
            req["op_id"] = json!(op());
            app.call(cmd, req)[key].clone()
        };
        made(
            "lib_story_update",
            json!({"story_id":story,"title":"Bến Vắng"}),
            "story",
        );
        let other = made("lib_story_create", json!({}), "story_id");
        made(
            "lib_story_update",
            json!({"story_id":other,"title":"Đảo Xa"}),
            "story",
        );
        let shelf = app.call("lib_shelf_list", json!({}));
        let (library, library_context) = (
            shelf["library_id"].clone(),
            shelf["library_context_id"].clone(),
        );
        let draft = made(
            "ed_doc_create",
            json!({"context_id":context,"title":"Ghi chép","doc_kind":"prose","language_tag":"vi"}),
            "doc_id",
        );
        let idea = |scope: &Value, body: &str| {
            made(
                "idea_create",
                json!({"scope_id":scope,"body":body}),
                "idea_id",
            )
        };
        let (own_idea, shared_idea) = (idea(&story, "Mưa đêm"), idea(&library, "Sương sớm"));
        made(
            "idea_share",
            json!({"idea_id":shared_idea,"story_id":story}),
            "",
        );
        let profile = |scope: &Value, title: &str| {
            made(
                "wiki_profile_create",
                json!({"scope_id":scope,"title":title,"type_codes":["character"]}),
                "profile_id",
            )
        };
        let profiles = [profile(&story, "Lão Lục"), profile(&story, "Cô Ba")];
        let shared_profile = profile(&library, "Thần Sông");
        made(
            "wiki_profile_share",
            json!({"profile_id":shared_profile,"story_id":story}),
            "",
        );
        Self {
            other,
            library_context,
            draft,
            idea: own_idea,
            shared_idea,
            profiles,
            shared_profile,
            case,
        }
    }
    fn app(&self) -> &Harness {
        &self.case.app
    }
    fn story(&self) -> Value {
        json!(self.case.story)
    }
    fn made(&self, cmd: &str, mut req: Value) -> Value {
        req["op_id"] = json!(op());
        self.app().call(cmd, req)
    }
    fn fail(&self, cmd: &str, mut req: Value) -> Value {
        req["op_id"] = json!(op());
        self.app().invoke(cmd, req).unwrap_err()
    }
    /// Mở Chương của Truyện khác ở khung chính.
    fn leave(&self) {
        let context = self
            .app()
            .call("lib_story_get", json!({"story_id":self.other}))["context_id"]
            .clone();
        let chapter = self.made("lib_chapter_create", json!({"story_id":self.other}));
        self.app()
            .open_main(&json!({"context_id":context,"doc_id":chapter["doc_id"]}));
    }
    /// Cất Truyện, trả mã lượt.
    fn store(&self) -> Value {
        let request = self.case.archive(self.case.story.0);
        self.app().call("vault_archive", request.clone());
        request["op_id"].clone()
    }
    /// Rời khung đang viết rồi cất Truyện.
    fn archive(&self) -> Value {
        self.leave();
        self.store()
    }
    /// Hàng của mục trong danh sách Lưu trữ chung, `null` khi không có.
    fn row(&self, object: &Value) -> Value {
        let list = self.app().call("vault_archive_list", json!({"limit":200}));
        let rows = list["items"].as_array().unwrap();
        let row = rows.iter().find(|row| row["object_id"] == *object);
        row.cloned().unwrap_or_default()
    }
    /// Lỗi vì cả Truyện đang ở Lưu trữ, có nêu đúng Truyện.
    fn assert_names_story(&self, error: &Value) {
        assert_eq!(error["code"], "notfound.archived", "{error}");
        let detail: Value = serde_json::from_str(error["detail"].as_str().unwrap()).unwrap();
        assert_eq!(detail, json!({"story_id":self.case.story}));
    }
    fn restore(&self) -> Value {
        let request = self.case.restore(self.case.story.0);
        self.app().call("vault_restore", request.clone());
        request["op_id"].clone()
    }
}
