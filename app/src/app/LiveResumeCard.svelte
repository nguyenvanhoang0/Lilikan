<!-- Điểm Viết tiếp của Thư viện trên kho thật (phiếu P-E26). Không tự vẽ thẻ: đọc điểm rồi đưa xuống đầu trang Thư
     viện, nơi có một dòng dưới tiêu đề và nút «Viết tiếp» (phiếu P-E73, quyết định TL 31/12). -->
<script lang="ts">
  import { tick } from "svelte";
  import { appCommands } from "../lib/bridge/app-commands";
  import type { WritingCommands } from "../lib/bridge/commands";
  import { rowName } from "../lib/features/archive/labels";
  import { findRow } from "../lib/features/archive/vault-list";
  import { draftStandIn, firstLine } from "../lib/features/library/draft-text";
  import type {
    ResumeHead,
    ResumeState,
  } from "../lib/features/library/resume-head";
  import type { Snippet } from "svelte";
  import {
    hideNote,
    readJourneyLines,
    type JourneyLine,
    type JourneyLines,
    type ResumeDoc,
  } from "./journey-lines";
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
    // Mở trang Lưu trữ ở đúng hàng của mục.
    onarchive: (id: string) => void;
    children: Snippet<[ResumeHead]>;
  }
  let { commands, onresume, onarchive, children }: Props = $props();

  const TIME = new Intl.DateTimeFormat("vi", {
    dateStyle: "short",
    timeStyle: "short",
  });

  // Không có trong tên do tác giả đặt.
  const TITLE_SLOT = "\u0000";

  // Điểm đọc được gần nhất, giữ trong phiên (phiếu P-E79). Mục ở Lưu trữ giữ mã chứ không giữ hàm mở: hàm thuộc
  // về lần dựng này.
  type Found =
    | { readonly kind: "none" }
    | {
        readonly kind: "archived";
        readonly line: string;
        readonly id: string;
      }
    | {
        readonly kind: "point";
        readonly lead: string;
        readonly title: string;
        readonly tail: string;
        readonly detail: string;
        readonly note: string | null;
      };
  const app = appCommands();
  const memory = remembered<Found>(app, "resume.card");
  const journeyMemory = remembered<JourneyLines>(app, "resume.journey");
  const settle = paintPart(memory.data !== null);
  // `null`: chưa đọc xong lần nào trong phiên.
  let found = $state.raw<Found | null>(memory.data);
  let journey = $state.raw<JourneyLines | null>(journeyMemory.data);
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

  interface Read {
    readonly found: Found;
    readonly journey: JourneyLines;
  }
  // Hai dòng của Hành trình viết hiện cùng lượt với chỗ viết tiếp, để đầu trang không nhảy.
  const withJourney = async (
    found: Found,
    doc: ResumeDoc | null,
  ): Promise<Read> => ({ found, journey: await readJourneyLines(app, doc) });

  async function read(): Promise<Read> {
    const res = await commands.edResumeGet({
      workspace_key: WORKSPACE_KEY,
      scope: { kind: "space" },
    });
    if (res.point === null) {
      const item = res.lost_archive_item;
      if (item === null) return withJourney({ kind: "none" }, null);
      // Chỗ viết lần trước đã vào Lưu trữ và không còn tài liệu nào khác để mở (phiếu P-F20, ca 8b). Không đọc được
      // tên thì vẫn chỉ được đường tới Lưu trữ.
      const row = await findRow(commands, item.kind, item.id).catch(() => null);
      return withJourney(
        {
          kind: "archived",
          line: row
            ? t("resume.card.archived", { name: rowName(row) })
            : t("resume.card.archived_unnamed"),
          id: item.id,
        },
        null,
      );
    }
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
    const story =
      home.story_title === null
        ? null
        : home.story_title.trim() || t("library.story.untitled");
    let title: string;
    // Câu dịch với `title` tùy chọn: một lần để nguyên chỗ trống mà cắt, một lần điền đủ cho chú giải.
    let place: (title: string) => string;
    if (home.kind === "draft") {
      title = home.title || (await untitled(target));
      place = (title) =>
        story === null
          ? t("library.resume.draft", { title })
          : t("library.resume.draft_in_story", { story, title });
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
      title = home.title || t("library.chapter.untitled");
      place = (title) =>
        no == null
          ? t("library.resume.chapter_unnumbered", {
              story: story ?? "",
              title,
            })
          : t("library.resume.chapter", { story: story ?? "", no, title });
    }
    const [lead = "", tail = ""] = place(TITLE_SLOT).split(TITLE_SLOT);
    const name = version ? versionName(version) : "";
    const point: Found = {
      kind: "point",
      lead,
      title,
      tail,
      detail: [
        place(title),
        saved
          ? t("library.resume.detail", {
              version: name,
              time: TIME.format(saved.saved_utc_ms),
            })
          : name,
      ]
        .filter(Boolean)
        .join("\n"),
      note:
        res.point_source === "main_pane"
          ? t(
              res.reason === null
                ? "resume.card.no_point"
                : "resume.card.lost_point",
            )
          : null,
    };
    return withJourney(point, {
      doc_id: target.doc_id,
      story_id: home.story_id,
    });
  }

  // Thay nội dung đầu trang. Nút vừa bấm biến mất cùng focus thì đưa focus tới nút của chỗ viết tiếp, không còn gì thì
  // tới tiêu đề Thư viện; focus đang ở nơi khác thì để yên (phiếu P-F20, hàng 6).
  async function show(next: Read): Promise<void> {
    const { document } = globalThis;
    const held =
      document.activeElement?.closest(
        "[data-resume-line], [data-resume-failed]",
      ) != null;
    memory.data = next.found;
    found = next.found;
    setJourney(next.journey);
    error = null;
    await tick();
    if (held) focusPoint();
  }

  function focusPoint(): void {
    const { document } = globalThis;
    if (document.activeElement !== document.body) return;
    const target =
      document.querySelector<HTMLElement>(
        "[data-resume-line] button, [data-resume-action] button",
      ) ?? document.getElementById("library-title");
    target?.focus();
  }

  function setJourney(next: JourneyLines): void {
    journeyMemory.data = next;
    journey = next;
  }

  async function hide(key: string): Promise<void> {
    hideNote(key);
    if (journey) setJourney({ ...journey, note: null });
    await tick();
    focusPoint();
  }

  const opener = ({ params }: JourneyLine) =>
    params && (() => app.navigate({ page: "feature", id: "journey", params }));

  $effect(() => {
    void attempt;
    let stopped = false;
    read().then(
      (next) =>
        settle(() => {
          if (!stopped) void show(next);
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
  function stateOf(known: Found | null): ResumeState {
    if (known?.kind === "point") return { ...known, failed };
    if (known?.kind === "archived") {
      const { kind, line, id } = known;
      return { kind, line, view: () => onarchive(id), failed };
    }
    if (failed) return { kind: "error", ...failed };
    return { kind: known === null ? "loading" : "none" };
  }
  const head = $derived<ResumeHead>({
    state: stateOf(found),
    journey: {
      note: journey?.note
        ? {
            text: journey.note.text,
            open: opener(journey.note),
            hide: hide.bind(null, journey.note.key),
          }
        : null,
      pin: journey?.pin
        ? { text: journey.pin.text, open: opener(journey.pin) }
        : null,
    },
    busy,
    open: () => void open(),
  });
</script>

{@render children(head)}
