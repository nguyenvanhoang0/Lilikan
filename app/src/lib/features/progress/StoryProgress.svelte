<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import {
    registerPendingSave,
    type SaveOutcome,
  } from "../../workspace/pending-saves";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { ContextId } from "../../types/gen/ContextId";
  import type { AppError } from "../../types/gen/AppError";
  import type { PubStoryProgressGetRes } from "../../types/gen/PubStoryProgressGetRes";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import ProgressPage from "./ProgressPage.svelte";
  import TargetsDialog from "./TargetsDialog.svelte";
  import { prepare, attempt, sendSteps } from "./progress-write";
  import { isComposing } from "../../ui/overlay/keyboard";
  import {
    chaptersOfAction,
    type ProgressAction,
    type ProgressData,
    type Readiness,
    type SavedText,
  } from "./progress";
  let { params }: FeatureViewProps = $props();
  const story = untrack(() => params.get("story")) as StoryId | null;
  const app = appCommands();
  const vault = app.vaultFolder();
  let context: ContextId;
  let data = $state.raw<PubStoryProgressGetRes>();
  let page = $state<{
    flush: () => void;
    keepFocus: (prefer?: "record") => Promise<void>;
  }>();
  let failedChapters = $state.raw<readonly string[]>([]);
  let places = $state(false);
  let adding = $state(false),
    name = $state(""),
    saving = $state(false),
    addError = $state("");
  let error = $state(""),
    failed = $state(""),
    waiting = $state(""),
    retryable = $state(false);
  let notice = $state<HTMLDivElement>();
  let warned = false;
  // Lõi đã từ chối vì công cụ tắt. Trang Truyện giữ tab này tới khi không còn gì chưa lưu, nên phải được báo lại
  // lúc tác giả đã đọc câu lỗi (phiếu P-F18, ca 6).
  let refused = false;
  let disposed = false;
  let loadingError = $state(false);
  type Job = ReturnType<typeof prepare> & {
    readonly chapters: readonly string[];
    // Việc rời hàng gửi: lõi đã ghi, hoặc không nhận.
    readonly settled?: (written: boolean) => void;
  };
  const queue: (Job & { done: () => void })[] = [];
  let running: Promise<void> | undefined;
  // Khung của trang khi chưa đọc được gì (phiếu P-F78).
  const NOTHING: PubStoryProgressGetRes = {
    enabled: true,
    story_title: "",
    language_tag: "",
    volumes: [],
    chapters: [],
    targets: [],
    readiness: [],
    untargeted: [],
    records: [],
    chapter_targets: [],
  };
  const view = $derived({
    ...(data ?? NOTHING),
    connected: true,
    enabled_stages: [
      "planned",
      "writing",
      "draft_done",
      "edited",
      "ready",
      "published",
    ],
  } as ProgressData);
  // Đi bằng địa chỉ của Soạn thảo: mô-đun này không gọi phần Phiên bản (phiếu P-F46). Vỏ bỏ phần sau dấu `?` khi đã nhận.
  function openSaved(saved: SavedText) {
    const published =
      saved.published_utc_ms === undefined
        ? ""
        : `&published=${saved.published_utc_ms}`;
    globalThis.location.hash = `#/studio/${encodeURIComponent(context)}/${encodeURIComponent(saved.doc_id)}?revision=${encodeURIComponent(saved.revision_id)}&version=${saved.version_no}${published}`;
  }
  function describe(e: unknown) {
    return (
      (e as { text?: string })?.text ??
      t("loi." + ((e as AppError)?.code ?? "internal.bug"))
    );
  }
  async function read() {
    if (
      !story ||
      !/^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/i.test(story)
    ) {
      globalThis.location.hash = "#/library";
      return;
    }
    if (!context)
      context = (await app.libStoryGet({ story_id: story })).context_id;
    const result = await attempt(() =>
      app.pubStoryProgressGet({ context_id: context }),
    );
    if (!disposed && vault === app.vaultFolder()) data = result;
  }
  async function load() {
    loadingError = false;
    try {
      await read();
    } catch (e) {
      if (
        !disposed &&
        !context &&
        ["notfound.object", "input.invalid"].includes((e as AppError).code)
      )
        globalThis.location.hash = "#/library";
      else {
        error = describe(e);
        loadingError = true;
      }
    }
  }
  // Chỉ đầu hàng được gửi. Khi A chưa rõ kết quả, giữ cả yêu cầu A và việc B phía sau.
  async function run(manual: boolean) {
    while (queue.length) {
      const work = queue[0];
      let problem: unknown;
      let replay = manual;
      try {
        if (app.vaultFolder() !== vault) throw new Error("Vault changed");
        try {
          await attempt(work.send);
        } catch (e) {
          if (manual || !(e as AppError).retry) throw e;
          replay = true;
          await attempt(work.send);
        }
      } catch (e) {
        problem = e;
      }
      manual = false;
      try {
        await read();
        if (
          replay &&
          (problem as AppError)?.code === "conflict.state" &&
          data &&
          work.reached(data)
        )
          problem = undefined;
      } catch (e) {
        loadingError = true;
        error = describe(e);
      }
      work.done();
      if (problem) {
        page?.flush();
        failed = work.name;
        failedChapters = work.chapters;
        retryable = !!(problem as AppError).retry;
        if (!retryable) queue.shift()?.settled?.(false);
        waiting = queue
          .slice(retryable ? 1 : 0)
          .map((w) => w.name)
          .join(", ");
        error = describe(problem);
        noteRefusal(problem);
        return;
      }
      retryable = false;
      queue.shift()?.settled?.(true);
      if (loadingError) {
        page?.flush();
        waiting = queue.map((w) => w.name).join(", ");
        return;
      }
    }
  }
  function noteRefusal(problem: unknown) {
    if ((problem as AppError).code !== "module.off") return;
    refused = true;
    app.features.invalidate();
  }
  function acknowledge() {
    if (!refused || error || addError || places) return;
    refused = false;
    app.features.invalidate();
  }
  function start(manual = false) {
    running ??= run(manual).finally(() => {
      running = undefined;
    });
    return running;
  }
  function capture(
    action: ProgressAction,
    settled?: (written: boolean) => void,
  ) {
    const job = {
      ...prepare(app, context, data!, action),
      chapters: chaptersOfAction(action),
      settled,
    };
    return () => enqueue(job);
  }
  function enqueue(job: Job) {
    warned = false;
    return new Promise<void>((done) => {
      queue.push({ ...job, done });
      if (!error) void start();
      else
        waiting = queue
          .slice(retryable ? 1 : 0)
          .map((w) => w.name)
          .join(", ");
    });
  }
  async function drain(closing: boolean): Promise<SaveOutcome> {
    page?.flush();
    // onclose của thông báo đợi tác vụ Hoàn tác trong cùng lượt.
    await Promise.resolve();
    while (running) await running;
    await creating;
    if (!queue.length && !failed) return "done";
    if (closing && warned) return "done";
    if (closing) warned = true;
    return "blocked";
  }
  function retry() {
    error = "";
    failed = "";
    failedChapters = [];
    waiting = "";
    warned = false;
    if (loadingError)
      void load().then(async () => {
        if (!loadingError && queue.length) void start(retryable);
        // Nút vừa bấm đã mất: đọc được thì về tiêu đề, lại lỗi thì về nút mới.
        await tick();
        const { activeElement, body } = globalThis.document;
        if (disposed || activeElement !== body) return;
        if (loadingError) notice?.querySelector("button")?.focus();
        else void page?.keepFocus();
      });
    else {
      void page?.keepFocus();
      void start(retryable).then(acknowledge);
    }
  }
  let creating: Promise<void> | undefined;
  // Hộp thêm nơi đăng là ô nhập tay nên hỏi; phần tự lưu ở trên giữ luật của P-E60, không hỏi.
  askAboutForm({
    open: () => adding,
    dirty: () => retyped(name),
    sending: () => saving,
    discard: closeAdding,
  });
  function closeAdding() {
    adding = false;
    addError = "";
    acknowledge();
  }
  // Đổi nơi mặc định xen giữa các lần ghi thì lõi từ chối lần ghi vào nơi cũ, nên gửi hết việc đang chờ trước.
  async function openPlaces() {
    page?.flush();
    await Promise.resolve();
    while (running) await running;
    if (!error) places = true;
  }
  // Mỗi lần gọi gửi tiếp các bước chưa xong, cùng `op_id`, rồi đọc lại.
  // `moving` là số Chương cần chuyển, đứng sau các bước khác; lỗi giữa chừng thì nói đã chuyển được mấy Chương.
  function placeJob(steps: readonly (() => Promise<unknown>)[], moving = 0) {
    const { send, left } = sendSteps(steps);
    return async (): Promise<string | null> => {
      warned = false;
      let problem: unknown;
      try {
        await send();
      } catch (e) {
        problem = e;
      }
      await load();
      if (!problem) return null;
      noteRefusal(problem);
      const reason = describe(problem);
      // Còn cả bước đặt mặc định thì chưa chuyển Chương nào.
      return moving > 0 && left() <= moving
        ? t("progress.targets.moved_part", {
            done: moving - left(),
            count: moving,
            reason,
          })
        : reason;
    };
  }
  function renamePlace(target_id: string, name: string) {
    const req = { op_id: newOpId(), target_id, name };
    return placeJob([() => app.pubTargetRename(req)]);
  }
  function setDefaultPlace(target_id: string, moved: readonly Readiness[]) {
    const { language_tag, chapters } = data!;
    const req = { op_id: newOpId(), target_id };
    const confirms = moved.flatMap(({ chapter_id, revision_id }) => {
      const chapter = chapters.find((c) => c.chapter_id === chapter_id);
      if (!chapter?.doc_id) return [];
      const confirm = {
        op_id: newOpId(),
        context_id: context,
        chapter_id: chapter.chapter_id,
        language_tag,
        target_id,
        doc_id: chapter.doc_id,
        revision_id,
      };
      return [() => app.pubReadinessConfirm(confirm)];
    });
    // Lõi chỉ nhận mốc sẵn sàng ở nơi mặc định, nên đặt mặc định trước rồi mới chuyển.
    return placeJob(
      [() => app.pubTargetDefaultSet(req), ...confirms],
      confirms.length,
    );
  }
  // Khi chưa biết lõi đã tạo hay chưa, chỉ được gửi lại cùng yêu cầu.
  let uncertainTarget = $state(false);
  let lastTarget:
    { name: string; op_id: ReturnType<typeof newOpId> } | undefined;
  async function add() {
    if (!story || saving || !name.trim()) return;
    saving = true;
    addError = "";
    warned = false;
    if (!lastTarget || (!uncertainTarget && lastTarget.name !== name.trim()))
      lastTarget = { name: name.trim(), op_id: newOpId() };
    const req = { story_id: story, ...lastTarget };
    const create = () => app.pubTargetCreate(req);
    const manualRetry = uncertainTarget;
    try {
      try {
        await attempt(create);
      } catch (e) {
        if (!(e as AppError).retry || (e as AppError).code === "db.disk_full")
          throw e;
        uncertainTarget = true;
        if (manualRetry) throw e;
        await attempt(create);
      }

      uncertainTarget = false;
      lastTarget = undefined;
      const more = (data?.targets.length ?? 0) > 0;
      adding = false;
      name = "";
      await load();
      // Thêm từ hộp «Nơi đăng» thì về lại hộp đó.
      if (more) places = true;
      else await page?.keepFocus("record");
    } catch (e) {
      addError = describe(e);
      noteRefusal(e);
    } finally {
      saving = false;
    }
  }
  function submitTarget() {
    if (!saving && name.trim()) creating = add();
  }
  function submitOnEnter(event: KeyboardEvent) {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    submitTarget();
  }
  // Trường bị khóa lúc đang gửi nên mất focus: gửi lỗi thì trả lại để sửa ngay.
  let targetField = $state<HTMLDivElement>();
  $effect(() => {
    if (addError && !saving && !uncertainTarget)
      targetField?.querySelector("input")?.focus();
  });
  onMount(() => {
    void load();
    const unregister = registerPendingSave(drain);
    return () => {
      disposed = true;
      unregister();
    };
  });
</script>

{#snippet warning()}
  {#if error}
    <div role="alert" class="warning" bind:this={notice}>
      <span>
        {error}
        {#if !data}{t("progress.unchanged")}{/if}
        {#if failed}{t("progress.failed", { name: failed })}{/if}
        {#if waiting}{t("progress.waiting", { name: waiting })}{/if}
      </span>
      {#if retryable || loadingError}<Button
          label={t("ui.basic.error_state.retry")}
          onclick={retry}
        />
      {:else}<Button label={t("progress.continue")} onclick={retry} />{/if}
    </div>
  {/if}
{/snippet}
<ProgressPage
  bind:this={page}
  data={view}
  situation={!data
    ? "loading"
    : !data.enabled
      ? "off"
      : app.readOnly()
        ? "read_only"
        : "normal"}
  blocked={!!error}
  unread={!data && !!error}
  failure={failedChapters.length
    ? {
        chapters: failedChapters,
        label: t(
          retryable || loadingError
            ? "ui.basic.error_state.retry"
            : "progress.continue",
        ),
      }
    : undefined}
  memoryKey={story ?? undefined}
  {warning}
  {capture}
  onretry={retry}
  onopensaved={openSaved}
  onstory={() => (globalThis.location.hash = "#/story/" + story)}
  onadd={() => (adding = true)}
  ontargets={() => void openPlaces()}
  embedded
/>
{#if data}
  <TargetsDialog
    bind:open={places}
    data={view}
    onrename={renamePlace}
    ondefault={setDefaultPlace}
    onadd={() => {
      places = false;
      adding = true;
    }}
    onclosed={acknowledge}
  />
{/if}
<Dialog busy={saving} bind:open={adding} title={t("progress.add_target")}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div bind:this={targetField} onkeydown={submitOnEnter}>
    <TextField
      label={t("progress.target_name")}
      bind:value={name}
      error={(!uncertainTarget && addError) || undefined}
      disabled={saving || uncertainTarget}
      required
    />
  </div>
  <!-- Chưa rõ lõi đã tạo hay chưa thì trường bị khóa: đây là lỗi của lượt gửi, không phải của chữ đã gõ. -->
  {#if uncertainTarget && addError}<p role="alert">{addError}</p>{/if}
  {#snippet footer()}
    <Button
      label={t("progress.dialog.cancel")}
      disabled={saving}
      onclick={closeAdding}
    />
    <Button
      label={uncertainTarget
        ? t("ui.basic.error_state.retry")
        : t("progress.add")}
      variant="primary"
      disabled={saving || !name.trim()}
      onclick={submitTarget}
    />
  {/snippet}
</Dialog>

<style>
  .warning span {
    flex: 1;
  }
  .warning {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-block-end: var(--space-3);
    padding: calc(var(--space-2) + var(--space-1) / 2)
      calc(var(--space-3) + var(--space-1) / 2);
    background: var(--color-error-bg);
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-error) 30%, transparent);
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
  }
</style>
