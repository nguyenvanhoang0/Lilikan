<!-- Thẻ Viết tiếp của Thư viện trên kho thật (phiếu P-E26). Chỉ hiện khi máy này có điểm, điểm đã vào Lưu trữ hoặc
     đọc điểm lỗi; Kệ đã có trạng thái đang tải riêng nên thẻ không chen thêm. -->
<script lang="ts">
  import { tick } from "svelte";
  import type { WritingCommands } from "../lib/bridge/commands";
  import { rowName } from "../lib/features/archive/labels";
  import { findRow } from "../lib/features/archive/vault-list";
  import { draftStandIn, firstLine } from "../lib/features/library/draft-text";
  import type { CardPlace } from "../lib/features/resume/resume";
  import ResumeCard from "../lib/features/resume/ResumeCard.svelte";
  import { versionName } from "../lib/features/versions/labels";
  import { t } from "../lib/i18n/translate";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import { WORKSPACE_KEY } from "../lib/workspace/writing-session";

  interface Props {
    commands: WritingCommands;
    // Mở chỗ đang viết; `false` khi điểm không còn.
    onresume: () => Promise<boolean>;
    // Mở trang Lưu trữ ở đúng hàng của mục.
    onarchive: (id: string) => void;
  }
  interface Point {
    readonly place: CardPlace;
    readonly version: string;
    readonly savedAt?: string;
    readonly standIn?: "no_point" | "lost_point";
  }
  // Chỗ viết lần trước đã vào Lưu trữ và không còn tài liệu nào khác để mở (phiếu P-F20, ca 8b).
  interface Archived {
    readonly id: string;
    readonly name: string | null;
  }
  interface Found {
    readonly point: Point | null;
    readonly archived: Archived | null;
  }

  let { commands, onresume, onarchive }: Props = $props();

  const TIME = new Intl.DateTimeFormat("vi", {
    dateStyle: "short",
    timeStyle: "short",
  });

  let host = $state<HTMLElement>();
  let point = $state.raw<Point | null>(null);
  let archived = $state.raw<Archived | null>(null);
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

  async function read(): Promise<Found> {
    const res = await commands.edResumeGet({
      workspace_key: WORKSPACE_KEY,
      scope: { kind: "space" },
    });
    if (res.point === null) {
      const item = res.lost_archive_item;
      if (item === null) return { point: null, archived: null };
      // Không đọc được tên thì vẫn chỉ được đường tới Lưu trữ.
      const row = await findRow(commands, item.kind, item.id).catch(() => null);
      return {
        point: null,
        archived: { id: item.id, name: row && rowName(row) },
      };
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
    const story = home.story_title || t("library.story.untitled");
    let place: CardPlace;
    if (home.kind === "draft") {
      place = {
        kind: "draft",
        story: home.story_id === null ? null : story,
        title: home.title || (await untitled(target)),
      };
    } else {
      const { chapters } = await commands.libChapterList({
        story_id: home.story_id,
        context_id: target.context_id,
        scope: "story",
        volume_id: null,
      });
      place = {
        kind: "chapter",
        story,
        no:
          chapters.find(({ doc_id }) => doc_id === target.doc_id)?.chapter_no ??
          null,
        title: home.title || t("library.chapter.untitled"),
        version: t(
          version_id === versions.main_version_id
            ? "resume.version.main"
            : "resume.version.draft",
        ),
      };
    }
    return {
      point: {
        place,
        version: version ? versionName(version) : "",
        savedAt: saved && TIME.format(saved.saved_utc_ms),
        ...(res.point_source === "main_pane"
          ? { standIn: res.reason === null ? "no_point" : "lost_point" }
          : {}),
      },
      archived: null,
    };
  }

  // Thay nội dung thẻ. Nút vừa bấm biến mất cùng focus thì đưa focus tới nút của thẻ, hết điểm thì tới tiêu đề
  // Thư viện; focus đang ở nơi khác thì để yên (phiếu P-F20, hàng 6).
  async function show(found: Found): Promise<void> {
    const { document } = globalThis;
    const held = host?.contains(document.activeElement) ?? false;
    ({ point, archived } = found);
    error = null;
    await tick();
    if (!held || document.activeElement !== document.body) return;
    const next =
      host?.querySelector<HTMLElement>("button") ??
      document.getElementById("library-title");
    next?.focus();
  }

  $effect(() => {
    void attempt;
    let stopped = false;
    read().then(
      (found) => {
        if (!stopped) void show(found);
      },
      (received: unknown) => {
        if (!stopped) error = received;
      },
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
</script>

<div bind:this={host}>
  {#if error !== null}
    <ErrorState {error} onretry={() => (attempt += 1)} />
  {:else if point !== null || archived !== null}
    <ResumeCard
      story=""
      {point}
      {archived}
      {busy}
      onresume={() => void open()}
      onarchive={() => archived && onarchive(archived.id)}
    />
  {/if}
</div>

<style>
  /* Chỉ để biết focus có đang ở trong thẻ không; thẻ vắng thì không để lại khe nào. */
  div {
    display: contents;
  }
</style>
