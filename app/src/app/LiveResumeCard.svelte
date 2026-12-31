<!-- Thẻ Viết tiếp của Thư viện trên kho thật (phiếu P-E26). Chỉ hiện khi máy này có điểm hoặc đọc điểm lỗi. Lần đọc
     đầu chậm thì giữ chỗ cao bằng thẻ, kèm «Đang tải…» (phiếu P-E79). -->
<script lang="ts">
  import { appCommands } from "../lib/bridge/app-commands";
  import type { WritingCommands } from "../lib/bridge/commands";
  import { draftStandIn, firstLine } from "../lib/features/library/draft-text";
  import type { CardPlace } from "../lib/features/resume/resume";
  import ResumeCard from "../lib/features/resume/ResumeCard.svelte";
  import { versionName } from "../lib/features/versions/labels";
  import { t } from "../lib/i18n/translate";
  import { paintPart } from "../lib/shell/first-paint.svelte";
  import { remembered } from "../lib/shell/session-memory";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import { WORKSPACE_KEY } from "../lib/workspace/writing-session";

  interface Props {
    commands: WritingCommands;
    // Mở chỗ đang viết; `false` khi điểm không còn.
    onresume: () => Promise<boolean>;
  }
  interface Point {
    readonly place: CardPlace;
    readonly version: string;
    readonly savedAt?: string;
    readonly standIn?: "no_point" | "lost_point";
  }

  let { commands, onresume }: Props = $props();

  const TIME = new Intl.DateTimeFormat("vi", {
    dateStyle: "short",
    timeStyle: "short",
  });

  // `point` trống ở bộ nhớ là đã đọc và máy này không có điểm.
  const memory = remembered<{ readonly point: Point | null }>(
    appCommands(),
    "resume.card",
  );
  const settle = paintPart(memory.data !== null);
  let known = $state(memory.data !== null);
  let point = $state.raw<Point | null>(memory.data?.point ?? null);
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
      place,
      version: version ? versionName(version) : "",
      savedAt: saved && TIME.format(saved.saved_utc_ms),
      ...(res.point_source === "main_pane"
        ? { standIn: res.reason === null ? "no_point" : "lost_point" }
        : {}),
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
          known = true;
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
</script>

<!-- Lượt đọc lại lỗi thì thẻ của lần trước vẫn dùng được, lỗi đứng trên nó. -->
{#if error !== null}
  <ErrorState {error} onretry={() => (attempt += 1)} />
{:else if !known}
  <div class="pending"><LoadingState /></div>
{/if}
{#if point !== null}
  <ResumeCard story="" {point} {busy} onresume={() => void open()} />
{/if}

<style>
  /* Cao bằng thẻ: ba dòng chữ, hai khoảng cách, đệm và viền của `ResumeCard`. */
  .pending {
    display: flex;
    align-items: center;
    box-sizing: border-box;
    min-block-size: calc(
      var(--line-height-label) + var(--line-height-body) +
        var(--line-height-secondary) + var(--space-1) * 2 + var(--space-3) * 2 +
        var(--border-width) * 2
    );
  }
</style>
