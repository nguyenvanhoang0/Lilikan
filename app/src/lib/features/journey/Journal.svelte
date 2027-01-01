<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import {
    showToast,
    dismissToast,
    type ToastRequest,
  } from "../../shell/toast";
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { PendingOp } from "../../bridge/pending-op";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import DailyGoal from "./DailyGoal.svelte";
  import JourneyPage from "./JourneyPage.svelte";
  import {
    applyMilestoneAction,
    DEFAULT_FILTER,
    localDay,
    type JourneyData,
    type JourneyFilter,
    type JourneyTab,
    type JourneySession,
    type JourneyPeriodKey,
    type MilestoneAction,
    type OutputRequest,
  } from "./journey";
  import { openJournal } from "./journal";
  import { writeProblem, type WriteProblem } from "./write-problem";
  import { inStudioTab } from "../../shell/tab-host";
  // `onback` chỉ dùng trong tab của Soạn thảo; trang riêng về trang Truyện.
  let { story, onback }: { story: string | null; onback: () => void } =
    $props();
  const embedded = inStudioTab();
  const app = appCommands();
  let journal: Awaited<ReturnType<typeof openJournal>>;
  let data = $state.raw<JourneyData>();
  let missing = $state(false),
    failed = $state(false),
    off = $state(false),
    loading = $state(false);
  let page = $state<{ focusHeading: () => void }>();
  let failure = $state<HTMLDivElement>();
  let period: JourneyPeriodKey = "current";
  // Giữ ở đây để lỗi rồi «Thử lại» không đưa tác giả về mục Phiên và kỳ này.
  let tab = $state<JourneyTab>("sessions");
  let filter = $state.raw<JourneyFilter>(DEFAULT_FILTER);
  // Khung của trang khi chưa có dữ liệu (phiếu P-F78): lần đọc lại giữ tên Truyện và các Quyển của lần đọc trước.
  let frame = $state.raw<JourneyData>({
    today: localDay(Date.now()),
    story_id: untrack(() => story) ?? "",
    story_title: "",
    volumes: [],
    docs: [],
    sessions: [],
    milestones: [],
    current_doc_id: null,
    gaps: [],
    stages: [],
  });
  let version = 0;
  let alive = true;
  let seen = new SvelteSet<string>();
  // Nút «Thử lại» biến mất khi đọc lại: tiêu điểm về tiêu đề, hoặc về nút mới nếu lại lỗi. Tác giả đã sang chỗ khác
  // thì không kéo về.
  async function refocus() {
    await tick();
    if (
      !alive ||
      globalThis.document.activeElement !== globalThis.document.body
    )
      return;
    if (failed) failure?.querySelector("button")?.focus();
    else page?.focusHeading();
  }

  async function reread() {
    await load();
    await refocus();
  }

  async function load() {
    version++;
    loading = false;
    failed = false;
    data = undefined;
    if (!story || !/^[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i.test(story)) {
      missing = true;
      return;
    }
    try {
      const result = await app
        .libStoryGet({ story_id: story as StoryId })
        .catch((e) => {
          if (isAppError(e) && e.code === "notfound.object") missing = true;
          throw e;
        });
      journal = await openJournal(app, result);
      const today = localDay(Date.now());
      const [enabled, sessions, milestones] = await Promise.all([
        app.features.isEnabled(journal.target, "jour.goal"),
        journal.sessions(today, period),
        journal.milestones(),
      ]);
      off = !enabled;
      seen = new SvelteSet();
      data = {
        today,
        story_id: result.story.story_id,
        story_title: result.story.title,
        volumes: result.volumes,
        docs: journal.docs,
        sessions,
        milestones,
        current_doc_id: null,
        gaps: [],
        stages: [],
      };
      frame = { ...data, docs: [], sessions: [], milestones: [] };
    } catch {
      failed = true;
    }
  }
  // Thông báo sống ở vỏ ứng dụng, còn quyền Hoàn tác chỉ sống cùng trang này.
  let undoToast: ToastRequest | undefined;
  function showUndo(request: ToastRequest) {
    if (alive) undoToast = showToast(request);
  }
  onMount(() => {
    void load();
    return () => {
      alive = false;
      if (undoToast) dismissToast(undoToast);
      version++;
    };
  });
  async function change(next: JourneyPeriodKey) {
    period = next;
    // Đang báo lỗi thì chỉ nhớ kỳ, «Thử lại» đọc kỳ đó.
    if (!data || failed) return;
    const token = ++version;
    loading = true;
    const today = localDay(Date.now());
    try {
      const sessions = await journal.sessions(today, next);
      if (token === version && data) {
        seen = new SvelteSet();
        data = { ...data, today, sessions };
      }
    } catch {
      if (token === version) failed = true;
    } finally {
      if (token === version) loading = false;
    }
  }
  function focus() {
    if (data && !failed && !loading && data.today !== localDay(Date.now()))
      void change(period);
  }
  function visible(rows: readonly JourneySession[]) {
    const token = version;
    for (const row of rows) {
      if (seen.has(row.session_id)) continue;
      seen.add(row.session_id);
      if (!row.note_count && (!row.doc_id || row.scope_id === story)) continue;
      void journal
        .details(row)
        .then(([doc, notes]) => {
          if (token !== version || !data) return;
          const docs =
            doc && !data.docs.some((d) => d.doc_id === doc.doc_id)
              ? [...data.docs, doc]
              : data.docs;
          if (docs !== data.docs || notes)
            data = {
              ...data,
              docs,
              sessions: notes
                ? data.sessions.map((s) => (s === row ? { ...s, notes } : s))
                : data.sessions,
            };
        })
        .catch(() => {
          if (token === version) failed = true;
        });
    }
  }
  const writes = new PendingOp();
  function send(action: MilestoneAction, op_id: OpId): Promise<unknown> {
    if (action.kind === "create") {
      const { scope, name } = action.milestone;
      return app.jourMilestoneCreate({ op_id, scope, name });
    }
    const req = { op_id, milestone_id: action.milestone_id };
    if (action.kind === "rename")
      return app.jourMilestoneRename({ ...req, name: action.name });
    if (action.kind === "hide")
      return app.jourMilestoneHiddenSet({ ...req, hidden: action.hidden });
    return action.kind === "pin" && action.pinned
      ? app.jourPinAdd(req)
      : app.jourPinRemove(req);
  }
  async function write(action: MilestoneAction): Promise<WriteProblem | null> {
    if (off || app.readOnly())
      return {
        message: t(off ? "loi.module.off" : "loi.vault.read_only"),
        pending: false,
      };
    // Gửi lại cùng tên và phạm vi sau khi mất phản hồi vẫn là lượt đó, dù form tạo lại mã và giờ.
    const key = JSON.stringify(
      action.kind === "create"
        ? [action.kind, action.milestone.scope, action.milestone.name]
        : action,
    );
    let done = action;
    try {
      await writes.run(key, (op_id) => {
        if (action.kind === "create")
          done = {
            kind: "create",
            milestone: { ...action.milestone, milestone_id: op_id },
          };
        return send(action, op_id);
      });
    } catch (e) {
      if (isAppError(e) && e.code === "module.off") {
        app.features.invalidate(journal.target);
        off = true;
      }
      return writeProblem(e);
    }
    // Đã ghi xong: hiện ngay, rồi mới đọc lại. Lượt đọc lại hỏng thì không báo như lượt ghi hỏng.
    if (data)
      data = {
        ...data,
        milestones: applyMilestoneAction(data.milestones, done),
      };
    await refreshMilestones();
    return null;
  }
  async function refreshMilestones() {
    try {
      const milestones = await journal.milestones();
      if (data) data = { ...data, milestones };
    } catch {
      // Giữ danh sách đang có.
    }
  }
</script>

<svelte:window onfocus={focus} />
{#snippet readFailure()}
  <div bind:this={failure}>
    <p role="alert">{t("journey.failure")}</p>
    <Button label={t("journey.retry")} onclick={() => void reread()} />
  </div>
{/snippet}
{#if missing}
  <h1>{t("journey.missing")}</h1>
  <a href="#/library">{t("journey.library")}</a>
{:else}
  <DailyGoal
    story={story as StoryId}
    ready={!!data && !failed}
    disabled={off || app.readOnly()}
    {showUndo}
    onday={focus}
    onoff={() => {
      app.features.invalidate(journal.target);
      off = true;
    }}
  >
    {#snippet children(goalButton: Snippet, goalLine: Snippet)}
      <JourneyPage
        bind:this={page}
        bind:tab
        bind:filter
        readOutput={(request: OutputRequest) => journal.output(request)}
        data={data ?? frame}
        situation={!data || failed
          ? "loading"
          : off
            ? "off"
            : app.readOnly()
              ? "read_only"
              : "normal"}
        live={{
          goalButton,
          goalLine,
          showUndo,
          visible,
          change,
          openToolset: () =>
            app.navigate({
              page: "feature",
              id: "toolset",
              params: new URLSearchParams({ story: story ?? "" }),
            }),
          loading,
          refreshMilestones: () => void refreshMilestones(),
          failure: failed ? readFailure : undefined,
        }}
        now={Date.now}
        onaction={write}
        onretry={() => void reread()}
        {embedded}
        onback={() => {
          if (embedded) onback();
          else globalThis.location.hash = "#/story/" + story;
        }}
      />
    {/snippet}
  </DailyGoal>
{/if}
