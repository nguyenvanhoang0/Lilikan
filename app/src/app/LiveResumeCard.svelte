<!-- Thẻ Viết tiếp của Thư viện trên kho thật (phiếu P-E26). Chỉ hiện khi máy này có điểm hoặc đọc điểm lỗi; Kệ đã có
     trạng thái đang tải riêng nên thẻ không chen thêm. -->
<script lang="ts">
  import type { WritingCommands } from "../lib/bridge/commands";
  import { draftStandIn } from "../lib/features/library/draft-text";
  import type { CardPlace } from "../lib/features/resume/resume";
  import ResumeCard from "../lib/features/resume/ResumeCard.svelte";
  import { versionName } from "../lib/features/versions/labels";
  import { t } from "../lib/i18n/translate";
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
  }

  let { commands, onresume }: Props = $props();

  const TIME = new Intl.DateTimeFormat("vi", {
    dateStyle: "short",
    timeStyle: "short",
  });

  let point = $state.raw<Point | null>(null);
  let error = $state.raw<unknown>(null);
  let attempt = $state(0);
  let busy = $state(false);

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
        title: home.title || draftStandIn(""),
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
    };
  }

  $effect(() => {
    void attempt;
    let stopped = false;
    read().then(
      (found) => {
        if (stopped) return;
        point = found;
        error = null;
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

{#if error !== null}
  <ErrorState {error} onretry={() => (attempt += 1)} />
{:else if point !== null}
  <ResumeCard story="" {point} {busy} onresume={() => void open()} />
{/if}
