// Vỏ máy bàn giả cho các ca mở kết quả Tìm kiếm (P-E81, P-F39).
// Màn Tìm kiếm mẫu không mở được kết quả, nên app chạy qua cầu Tauri như bản máy bàn: mọi lệnh giao cho bộ lệnh mẫu,
// riêng tìm kiếm trả một đoạn khớp ở `searchFound`.
export function desktopShell() {
  window.isTauri = true;
  window.searchFound = {
    context_id: "00000000-0000-0000-0000-000000000011",
    doc_id: "00000000-0000-0000-0000-000000000014",
    segment_key: "/content/0",
    offset_utf16: 5,
  };
  const status = { updating: false, generation: 1, analyzer_version: 1 };
  let sample;
  const loadSample = async () => {
    const { sampleCommands, sampleOptionsFor } =
      await import("/src/lib/bridge/sample-commands.ts");
    return sampleCommands(sessionStorage, sampleOptionsFor(""));
  };
  const invoke = async (command, args) => {
    const found = window.searchFound;
    const revision_id = () =>
      JSON.parse(sessionStorage.getItem("lilikan.sample") ?? "{}").docs?.[
        found.doc_id
      ]?.revision_id;
    switch (command) {
      case "plugin:event|listen":
        return 1;
      case "plugin:window|is_maximized":
        return false;
      case "search_status":
        return status;
      case "search_query":
        // `searchRows`: số Chương có khớp, để danh sách có nhiều trang; 0 là không có kết quả.
        return {
          hits: Array.from({ length: window.searchRows ?? 1 }, (_, row) => ({
            source_part: "n3",
            source_kind: "doc",
            source_id: row === 0 ? found.doc_id : `row-${row}`,
            context_id: found.context_id,
            revision_id: found.revision_id ?? revision_id(),
            segment_key: found.segment_key,
            excerpt: "ông Sáu",
            match_utf16: [0, 3],
            title: "",
            volume_title: null,
            chapter_title: row === 0 ? "Kết quả" : `Kết quả ${row}`,
          })),
          counts: {
            segments: window.searchRows ?? 1,
            chapters_matched: window.searchRows ?? 1,
            chapters_in_scope: 1,
            drafts_matched: 0,
          },
        };
      case "search_target_resolve":
        return {
          status: "khop",
          doc_id: found.doc_id,
          revision_id: args.req.hit.revision_id,
          position: {
            kind: "segment",
            segment_key: found.segment_key,
            offset_utf16: found.offset_utf16,
          },
          // `searchFound.old`: kết quả ở mốc cũ, kèm chữ của mốc đó; hỏi bản chính thì như thường.
          snapshot:
            found.old && args.req.version === "hit_revision"
              ? {
                  doc_id: found.doc_id,
                  version_id: "old-version",
                  revision_id: args.req.hit.revision_id,
                  language_tag: "vi-VN",
                  can_edit: false,
                  resume: null,
                  content: {
                    type: "doc",
                    content: [
                      {
                        type: "paragraph",
                        attrs: { id: "old-paragraph" },
                        content: [{ type: "text", text: found.old }],
                      },
                    ],
                  },
                }
              : null,
        };
    }
    if (command.startsWith("plugin:")) return undefined;
    // Bộ lệnh mẫu chưa coi Doc của Chương đã lưu trữ là không còn, như lõi (`doc_place`).
    if (command === "lib_doc_place_get") {
      const { archive } = JSON.parse(
        sessionStorage.getItem("lilikan.sample") ?? "{}",
      );
      if (JSON.stringify(archive?.removed ?? {}).includes(args.req.doc_id))
        throw {
          code: "notfound.object",
          retry: false,
          detail: null,
          fields: null,
        };
    }
    sample ??= loadSample();
    const name = command.replace(/_([a-z])/g, (_, letter) =>
      letter.toUpperCase(),
    );
    const run = (await sample)[name];
    if (!run) throw { code: "internal.bug", retry: false, detail: command };
    return run(args?.req ?? {});
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" } },
    transformCallback: () => 1,
    invoke,
  };
}
