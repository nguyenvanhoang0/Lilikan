<script lang="ts">
  import {
    showToast,
    dismissToast,
    type ToastRequest,
  } from "../../shell/toast";
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { PendingOp } from "../../bridge/pending-op";
  import type { JourSessionDoc } from "../../types/gen/JourSessionDoc";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import { t } from "../../i18n/translate";
  import { readActiveGap } from "../../workspace/active-gap.svelte";
  import { answered } from "../../workspace/idea-writes";
  import Button from "../../ui/basic/Button.svelte";
  import DailyGoal from "./DailyGoal.svelte";
  import JourneyPage from "./JourneyPage.svelte";
  import {
    applyMilestoneAction,
    localDay,
    shownDay,
    shownRange,
    type JourneyData,
    type JourneyFilter,
    type JourneyTab,
    type MilestoneAction,
    type OutputRequest,
    type SessionRequest,
  } from "./journey";
  import { openJournal } from "./journal";
  import { goalAnswered } from "./goal-request.svelte";
  import type { JourneyPlace } from "./journey-link";
  import { SessionNotes } from "./session-notes.svelte";
  import SessionList from "./SessionList.svelte";
  import { writeProblem, type WriteProblem } from "./write-problem";
  import { inStudioTab } from "../../shell/tab-host";
  // `onback` chỉ dùng trong tab của Soạn thảo; trang riêng về trang Truyện.
  // `place`: tab, phạm vi, kỳ và phiên cần tới, khi mở từ Thư viện.
  let {
    story,
    place,
    onback,
  }: { story: string | null; place: JourneyPlace; onback: () => void } =
    $props();
  const embedded = inStudioTab();
  const app = appCommands();
  let journal = $state.raw() as Awaited<ReturnType<typeof openJournal>>;
  let data = $state.raw<JourneyData>();
  let missing = $state(false),
    failed = $state(false),
    off = $state(false);
  let recordingOff = $state<"library" | "story" | null>(null);
  let page = $state<{
    focusHeading: () => void;
    resetFilter: () => Promise<void>;
  }>();
  let failure = $state<HTMLDivElement>();
  let goal = $state<{ refresh: () => Promise<void> }>();
  let list = $state<{ refresh: () => Promise<void> }>();
  // Giữ ở đây để lỗi rồi «Thử lại» không đưa tác giả về mục Phiên và kỳ này.
  let tab = $state<JourneyTab>(untrack(() => place.tab));
  let filter = $state.raw<JourneyFilter>(untrack(() => place.filter));
  let target = $state(untrack(() => place.session));
  // Khung của trang khi chưa có dữ liệu (phiếu P-F78): lần đọc lại giữ tên Truyện và các Quyển của lần đọc trước.
  let frame = $state.raw<JourneyData>({
    today: localDay(Date.now()),
    story_id: untrack(() => story) ?? "",
    story_title: "",
    volumes: [],
    docs: [],
    milestones: [],
    current_doc_id: null,
    stages: [],
  });
  let alive = true;
  const notes = new SessionNotes(app, { showUndo, onoff: turnedOff });
  const locked = $derived(
    off
      ? t("loi.module.off")
      : app.readOnly()
        ? t("loi.vault.read_only")
        : undefined,
  );
  // Tách riêng để cột mốc đổi thì không đọc lại Phiên.
  const today = $derived((data ?? frame).today);
  const sessionRequest = $derived<SessionRequest>({
    scope: filter.scope,
    ...shownRange(today, filter),
  });

  function turnedOff() {
    app.features.invalidate(journal.target);
    off = true;
  }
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

  // Câu về cách tính phút viết. Đọc lỗi thì câu giữ số đang hiện.
  const readGap = () => void readActiveGap(app).catch(() => undefined);

  // Tab hiện ra lại thì đọc lại phiên, kể cả trong cùng ngày. Sang ngày mới thì kỳ đổi theo `today`, mục Phiên tự đọc.
  function reappear() {
    if (!data || failed) return;
    void readRecording(data.story_id as StoryId);
    readGap();
    void goal?.refresh();
    if (data.today === localDay(Date.now())) void list?.refresh();
    else focus();
  }

  // Tab khuất của Soạn thảo vẫn gắn và mang `inert`; bỏ `inert` là tab vừa hiện ra.
  let host = $state<HTMLDivElement>();
  $effect(() => {
    const panel = host?.closest('[role="tabpanel"][data-panel]');
    if (!panel) return;
    let hidden = panel.hasAttribute("inert");
    const observer = new globalThis.MutationObserver(() => {
      const now = panel.hasAttribute("inert");
      if (hidden && !now) reappear();
      hidden = now;
    });
    observer.observe(panel, { attributeFilter: ["inert"] });
    return () => observer.disconnect();
  });

  async function load() {
    failed = false;
    data = undefined;
    if (!story || !/^[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i.test(story)) {
      missing = true;
      return;
    }
    try {
      const result = await answered(
        app.libStoryGet({ story_id: story as StoryId }),
      ).catch((e) => {
        // Cột mốc ghim có thể thuộc một Truyện đã vào Lưu trữ.
        if (isAppError(e) && e.code.startsWith("notfound.")) missing = true;
        throw e;
      });
      journal = await answered(openJournal(app, result));
      const today = localDay(Date.now());
      const [enabled, milestones] = await answered(
        Promise.all([
          app.features.isEnabled(journal.target, "jour.goal"),
          journal.milestones(),
        ]),
      );
      off = !enabled;
      void readRecording(result.story.story_id);
      data = {
        today,
        story_id: result.story.story_id,
        story_title: result.story.title,
        // Cùng cách gọi với trang Truyện, kể cả Quyển chưa đặt tên.
        volumes: result.volumes.map(({ volume_id, title }, index) => ({
          volume_id,
          title: title
            ? t("library.story.volume_full", { number: index + 1, title })
            : t("library.story.volume_full_untitled", { number: index + 1 }),
        })),
        docs: journal.docs,
        milestones,
        current_doc_id: null,
        stages: [],
      };
      frame = { ...data, docs: [], milestones: [] };
    } catch {
      failed = true;
      // Như khi đọc mục tiêu lỗi: hộp không tự bật ở lượt đọc sau.
      goalAnswered({ story: story as StoryId });
    }
  }
  // Thông báo sống ở vỏ ứng dụng, còn quyền Hoàn tác chỉ sống cùng trang này.
  let undoToast: ToastRequest | undefined;
  function showUndo(request: ToastRequest) {
    if (alive) undoToast = showToast(request);
  }
  onMount(() => {
    void load();
    readGap();
    return () => {
      alive = false;
      if (undoToast) dismissToast(undoToast);
    };
  });
  function focus() {
    const now = localDay(Date.now());
    if (data && data.today !== now) data = { ...data, today: now };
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
    if (locked) return { message: locked, pending: false };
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
        return answered(send(action, op_id));
      });
    } catch (e) {
      if (isAppError(e) && e.code === "module.off") turnedOff();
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
      const milestones = await answered(journal.milestones());
      if (data) data = { ...data, milestones };
    } catch {
      // Giữ danh sách đang có.
    }
  }

  async function openDoc(doc: JourSessionDoc, title: string) {
    try {
      const found = await answered(journal.find(doc));
      if (!alive) return;
      if (typeof found !== "string")
        return void app.navigate({ page: "studio", target: found });
      showToast({
        message: t(`journey.sessions.doc_${found}`, { title }),
        onview:
          found === "archived"
            ? () =>
                app.navigate({
                  page: "feature",
                  id: "archive",
                  params: new URLSearchParams(),
                })
            : undefined,
      });
    } catch (e) {
      if (alive) showToast({ message: writeProblem(e).message });
    }
  }

  function leave() {
    if (embedded) onback();
    else globalThis.location.hash = "#/story/" + story;
  }

  function reached(found: boolean) {
    // Bài có thể đã dời khỏi Truyện sau phiên đó: tìm ở mọi phạm vi một lần rồi thôi.
    if (!found && filter.scope !== "all") filter = { ...filter, scope: "all" };
    else target = undefined;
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
  <DailyGoal
    bind:this={goal}
    story={story as StoryId}
    title={frame.story_title}
    ready={!!data && !failed}
    disabled={off || app.readOnly()}
    reason={locked}
    {showUndo}
    onday={focus}
    onoff={turnedOff}
  >
    {#snippet children(goalButton: Snippet, goalLine: Snippet)}
      <JourneyPage
        bind:this={page}
        bind:tab
        bind:filter
        readOutput={(request: OutputRequest) =>
          answered(journal.output(request))}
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
          refreshMilestones: () => void refreshMilestones(),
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
          failure: failed ? readFailure : undefined,
        }}
        now={Date.now}
        onaction={write}
        onretry={() => void reread()}
        {embedded}
        onback={leave}
      >
        {#snippet sessions()}
          <SessionList
            bind:this={list}
            request={sessionRequest}
            read={(request: SessionRequest) =>
              answered(
                journal.sessions(request, -new Date().getTimezoneOffset()),
              )}
            {today}
            day={shownDay(today, filter)}
            docs={journal.docs}
            story_title={(data ?? frame).story_title}
            place={(doc: JourSessionDoc) => journal.place(doc)}
            {notes}
            {locked}
            {target}
            ontarget={reached}
            onopendoc={(doc: JourSessionDoc, title: string) =>
              void openDoc(doc, title)}
            onperiod={(through: string | null) =>
              (filter = { scope: filter.scope, through })}
            onreset={() => void page?.resetFilter()}
            backLabel={t(embedded ? "journey.back" : "journey.return")}
            onback={leave}
            onrestored={() => page?.focusHeading()}
          />
        {/snippet}
      </JourneyPage>
    {/snippet}
  </DailyGoal>
{/if}
