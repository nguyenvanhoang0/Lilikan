<!-- Điểm Viết tiếp của Thư viện trên kho thật (phiếu P-E26). Không tự vẽ thẻ: đọc điểm rồi đưa xuống đầu trang Thư
     viện, nơi có một dòng dưới tiêu đề và nút «Viết tiếp» (phiếu P-E73, quyết định TL 31/12). -->
<script lang="ts">
  import { appCommands } from "../lib/bridge/app-commands";
  import type { WritingCommands } from "../lib/bridge/commands";
  import { draftStandIn, firstLine } from "../lib/features/library/draft-text";
  import type { ResumeHead } from "../lib/features/library/resume-head";
  import type { Snippet } from "svelte";
  import { versionName } from "../lib/features/versions/labels";
  import { t } from "../lib/i18n/translate";
  import { paintPart } from "../lib/shell/first-paint.svelte";
  import { remembered } from "../lib/shell/session-memory";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import { WORKSPACE_KEY } from "../lib/workspace/writing-session";

  interface Props {
    commands: WritingCommands;
    // Mở chỗ đang viết; `false` khi điểm không còn.
    onresume: () => Promise<boolean>;
    children: Snippet<[ResumeHead]>;
  }
  interface Point {
    readonly line: string;
    readonly detail: string;
    readonly note: string | null;
  }

  let { commands, onresume, children }: Props = $props();

  const TIME = new Intl.DateTimeFormat("vi", {
    dateStyle: "short",
    timeStyle: "short",
  });

  // `point` trống ở bộ nhớ là đã đọc và máy này không có điểm; `undefined` là chưa đọc xong lần nào trong phiên
  // (phiếu P-E79).
  const memory = remembered<{ readonly point: Point | null }>(
    appCommands(),
    "resume.card",
  );
  const settle = paintPart(memory.data !== null);
  let point = $state.raw<Point | null | undefined>(memory.data?.point);
  let error = $state.raw<unknown>(null);
  let attempt = $state(0);
  let busy = $state(false);

  // Bản thảo chưa đặt tên lấy dòng đầu như danh sách bản thảo. Đọc như khung phụ nên không tính là một lần mở; đọc
  // lỗi thì thẻ vẫn dùng được với chữ thay tên.
  async function untitled(target: DocTarget): Promise<string> {
    const line = await commands
      .edDocOpen({
        pane_id: "resume-card",
        is_main_pane: false,
        workspace_key: null,
        continue_writing: false,
        ...target,
      })
      .then(
        ({ content }) => firstLine(content),
        () => "",
      );
    return draftStandIn(line);
  }

  async function read(): Promise<Point | null> {
    const res = await commands.edResumeGet({
      workspace_key: WORKSPACE_KEY,
      scope: { kind: "space" },
    });
    if (res.point === null) return null;
    const { target, version_id, revision_id } = res.point;
    const [home, versions] = await Promise.all([
      commands.libDocPlaceGet(target),
      commands.verList(target),
    ]);
    const version = versions.versions.find(
      (entry) => entry.version_id === version_id,
    );
    const saved = versions.revisions.find(
      (entry) => entry.revision_id === revision_id,
    );
    let line: string;
    if (home.kind === "draft") {
      line = t("library.resume.draft", {
        title: home.title || (await untitled(target)),
      });
    } else {
      const { chapters } = await commands.libChapterList({
        story_id: home.story_id,
        context_id: target.context_id,
        scope: "story",
        volume_id: null,
      });
      const no = chapters.find(
        ({ doc_id }) => doc_id === target.doc_id,
      )?.chapter_no;
      const title = home.title || t("library.chapter.untitled");
      line = no == null ? title : t("library.resume.chapter", { no, title });
    }
    const name = version ? versionName(version) : "";
    return {
      line,
      detail: saved
        ? t("library.resume.detail", {
            version: name,
            time: TIME.format(saved.saved_utc_ms),
          })
        : name,
      note:
        res.point_source === "main_pane"
          ? t(
              res.reason === null
                ? "resume.card.no_point"
                : "resume.card.lost_point",
            )
          : null,
    };
  }

  $effect(() => {
    void attempt;
    let stopped = false;
    read().then(
      (found) =>
        settle(() => {
          if (stopped) return;
          memory.data = { point: found };
          point = found;
          error = null;
        }),
      (received: unknown) =>
        settle(() => {
          if (!stopped) error = received;
        }),
    );
    return () => {
      stopped = true;
    };
  });

  async function open() {
    if (busy) return;
    busy = true;
    try {
      if (!(await onresume())) attempt += 1;
    } catch (received) {
      error = received;
    } finally {
      busy = false;
    }
  }

  // Đọc lại hay mở bị lỗi thì điểm đã biết vẫn dùng được, lỗi đứng dưới nó (phiếu P-E79).
  const failed = $derived(
    error === null ? null : { error, retry: () => (attempt += 1) },
  );
  const head = $derived<ResumeHead>({
    state: point
      ? { kind: "point", ...point, failed }
      : failed
        ? { kind: "error", ...failed }
        : { kind: point === undefined ? "loading" : "none" },
    busy,
    open: () => void open(),
  });
</script>

{@render children(head)}
