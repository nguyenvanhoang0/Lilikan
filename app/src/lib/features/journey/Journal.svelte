<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import {
    showToast,
    dismissToast,
    type ToastRequest,
  } from "../../shell/toast";
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import type { StoryId } from "../../types/gen/StoryId";
  import { t } from "../../i18n/translate";
  import { answered } from "../../workspace/idea-writes";
  import Button from "../../ui/basic/Button.svelte";
  import DailyGoal from "./DailyGoal.svelte";
  import JourneyPage from "./JourneyPage.svelte";
  import {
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
  import { goalAnswered } from "./goal-request.svelte";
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
    writing = $state(false),
    loading = $state(false);
  let message = $state("");
  let recordingOff = $state<"library" | "story" | null>(null);
  let retry = $state<(() => void) | null>(null);
  let page = $state<{ focusHeading: () => void }>();
  let failure = $state<HTMLDivElement>();
  let goal = $state<{ refresh: () => Promise<void> }>();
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

  function retryWrite() {
    retry?.();
    void refocus();
  }

  // Khoảng tắt ở Thư viện phủ mọi Truyện. Đọc lỗi thì không báo gì, phần khác của màn vẫn dùng được.
  async function readRecording(id: StoryId) {
    const on = async (target: { kind: "story"; id: StoryId } | null) =>
      (await app.cfgLocalGet({ key: "journal.enabled", target })).value !==
      false;
    try {
      const next = !(await on(null))
        ? "library"
        : !(await on({ kind: "story", id }))
          ? "story"
          : null;
      if (alive) recordingOff = next;
    } catch {
      if (alive) recordingOff = null;
    }
  }

  // Tab hiện ra lại thì đọc lại phiên, kể cả trong cùng ngày; danh sách đang có vẫn đứng yên tới khi đọc xong.
  async function reappear() {
    if (!data || failed || loading) return;
    void readRecording(data.story_id as StoryId);
    void goal?.refresh();
    const today = localDay(Date.now());
    if (data.today !== today) return void change(period);
    const token = version;
    try {
      const sessions = await journal.sessions(today, period);
      if (token === version && data) {
        seen = new SvelteSet();
        data = { ...data, sessions };
      }
    } catch {
      // Lượt đọc ngầm hỏng thì giữ danh sách đang có.
    }
  }

  // Tab khuất của Soạn thảo vẫn gắn và mang `inert`; bỏ `inert` là tab vừa hiện ra.
  let host = $state<HTMLDivElement>();
  $effect(() => {
    const panel = host?.closest('[role="tabpanel"][data-panel]');
    if (!panel) return;
    let hidden = panel.hasAttribute("inert");
    const observer = new globalThis.MutationObserver(() => {
      const now = panel.hasAttribute("inert");
      if (hidden && !now) void reappear();
      hidden = now;
    });
    observer.observe(panel, { attributeFilter: ["inert"] });
    return () => observer.disconnect();
  });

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
      const result = await answered(
        "libStoryGet",
        app.libStoryGet({ story_id: story as StoryId }),
      ).catch((e) => {
        if (isAppError(e) && e.code === "notfound.object") missing = true;
        throw e;
      });
      journal = await answered("jourSessionList", openJournal(app, result));
      const today = localDay(Date.now());
      const [enabled, sessions, milestones] = await answered(
        "jourSessionList",
        Promise.all([
          app.features.isEnabled(journal.target, "jour.goal"),
          journal.sessions(today, period),
          journal.milestones(),
        ]),
      );
      off = !enabled;
      void readRecording(result.story.story_id);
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
      // Như khi đọc mục tiêu lỗi: hộp không tự bật ở lượt đọc sau.
      goalAnswered();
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
      const sessions = await answered(
        "jourSessionList",
        journal.sessions(today, next),
      );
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
  async function write(action: MilestoneAction): Promise<boolean> {
    if (
      !alive ||
      writing ||
      retry ||
      off ||
      app.readOnly() ||
      action.kind === "undo_create"
    )
      return false;
    const op_id = newOpId();
    message = "";
    let committed = false;
    // Giữ ý định của tác giả qua lượt chưa có phản hồi. Sau khi ghi thành công chỉ đọc lại.
    while (alive) {
      writing = true;
      try {
        if (!committed) {
          if (action.kind === "create") {
            const { scope, name } = action.milestone;
            await answered(
              "jourMilestoneCreate",
              app.jourMilestoneCreate({ op_id, scope, name }),
            );
          } else {
            const req = { op_id, milestone_id: action.milestone_id };
            if (action.kind === "rename")
              await answered(
                "jourMilestoneRename",
                app.jourMilestoneRename({ ...req, name: action.name }),
              );
            else if (action.kind === "hide")
              await answered(
                "jourMilestoneHiddenSet",
                app.jourMilestoneHiddenSet({
                  ...req,
                  hidden: action.hidden,
                }),
              );
            else if (action.pinned)
              await answered("jourPinAdd", app.jourPinAdd(req));
            else await answered("jourPinRemove", app.jourPinRemove(req));
          }
          committed = true;
        }
        const milestones = await answered(
          "jourMilestoneList",
          journal.milestones(),
        );
        if (data) data = { ...data, milestones };
        return alive;
      } catch (e) {
        if (isAppError(e) && e.code === "module.off") {
          app.features.invalidate(journal.target);
          off = true;
          return false;
        }
        message = isAppError(e) ? t("loi." + e.code) : t("loi.internal.bug");
        // Cầu IPC cũng trả internal.bug khi mất phản hồi sau commit. Giữ op_id
        // và nội dung cho tới khi biết kết quả, khác với lỗi xác thực dứt khoát.
        if (
          !committed &&
          isAppError(e) &&
          !e.retry &&
          e.code !== "internal.bug"
        )
          return false;
        await new Promise<void>((resolve) => {
          retry = resolve;
        });
        retry = null;
        message = "";
      } finally {
        writing = false;
      }
    }
    return false;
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
  <div hidden bind:this={host}></div>
  {#if message}<p role="alert">{message}</p>{/if}{#if retry}<Button
      label={t("journey.retry")}
      onclick={retryWrite}
    />{/if}
  <DailyGoal
    bind:this={goal}
    story={story as StoryId}
    ready={!!data && !failed}
    disabled={off || app.readOnly()}
    reason={off
      ? t("loi.module.off")
      : app.readOnly()
        ? t("loi.vault.read_only")
        : undefined}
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
        readOutput={(request: OutputRequest) =>
          answered("jourOutputGet", journal.output(request))}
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
              // Lõi hỏi `jour.goal` ở Thư viện, nên bật lại ở «Mặc định cho Truyện mới» (P-F51, ca 8b).
              params: new URLSearchParams({ scope: "new-story" }),
            }),
          recordingOff,
          openRecording: () =>
            app.navigate({ page: "settings", group: "data" }),
          loading,
          busy: writing || !!retry,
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
