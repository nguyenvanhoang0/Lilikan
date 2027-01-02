<!-- Nối màn nhập bản thảo với kho đang mở (phiếu P-F66). Vào màn là mở ngay hộp chọn tệp của hệ điều hành; hủy hộp đó thì
     về nơi vừa đứng. Tệp, phần chỉnh và việc nền ở `ManuscriptSession`. -->
<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { AppError } from "../../types/gen/AppError";
  import type { FileImportSplit } from "../../types/gen/FileImportSplit";
  import type { ShelfStory } from "../../types/gen/ShelfStory";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { readShelfStories } from "../../workspace/shelf-pages";
  import ImportManuscript from "./ImportManuscript.svelte";
  import JobCard from "./JobCard.svelte";
  import type { ManuscriptEdits } from "./manuscript";
  import { manuscriptError, namingFile } from "./manuscript-labels";
  import {
    manuscriptSession,
    type ManuscriptOrder,
  } from "./manuscript-session";
  import {
    readTarget,
    type TargetForm,
    type TargetStory,
  } from "./manuscript-target";
  import Pane from "./Pane.svelte";
  import { jobActive, type TransferError } from "./transfer";

  let { params, onback }: FeatureViewProps = $props();

  const app = appCommands();
  const session = manuscriptSession(app);
  const work = $derived(session.state);
  const readOnly = $derived(app.readOnly());

  let stories = $state.raw<readonly ShelfStory[] | null>(null);
  let language = $state<string | null>(null);
  let shelfError = $state.raw<unknown>(null);
  let story = $state.raw<TargetStory | null>(null);
  let storyError = $state.raw<unknown>(null);
  let alive = true;

  function messageOf(error: AppError, paths: readonly string[] = []): string {
    const message = manuscriptError(error) ?? app.backupError(error).message;
    return namingFile(message, error, paths);
  }

  function jobError(error: AppError): TransferError {
    const files = work.preview?.files ?? [];
    const message = messageOf(
      error,
      files.map(({ path }) => path),
    );
    // Mọi lỗi đều để kho như trước, nên nhập lại là lượt mới; gửi chưa có trả lời thì phiên tự gửi lại đúng lượt cũ.
    return { message, action: "retry", label: t("settings.job.restart") };
  }

  // Hủy hộp chọn mở ngay lúc vào màn thì về nơi vừa đứng; hủy hộp tự bấm mở thì ở lại.
  async function pickFirst(): Promise<void> {
    const shown = await session.pick();
    if (!shown && alive) onback();
  }

  async function readLibrary(): Promise<void> {
    shelfError = null;
    try {
      const shelf = await readShelfStories((req) => app.libShelfList(req));
      stories = shelf.stories;
      if (shelf.library_id === null) return;
      const { settings } = await app.cfgScopeGet({
        target: { kind: "library", id: shelf.library_id },
      });
      const value = settings["lang.default"]?.value;
      if (typeof value === "string" && value !== "") language = value;
    } catch (reason) {
      // Không đọc được mặc định thì để lõi tự dùng; không đọc được Kệ thì báo cạnh ô đích.
      if (stories === null) shelfError = reason;
    }
  }

  const storyId = $derived(work.target.storyId);
  let attempt = $state(0);
  $effect(() => {
    const id = storyId;
    void attempt;
    story = null;
    storyError = null;
    if (id === null) return;
    let current = true;
    void readTarget(app, id).then(
      (read) => {
        if (current) story = read;
      },
      (reason: unknown) => {
        if (current) storyError = reason;
      },
    );
    return () => {
      current = false;
    };
  });

  // Nút «Nhập lại» của thẻ gửi lại đúng phần đang hiện trên màn.
  let form = $state<{ submit: () => void }>();

  onMount(() => {
    const held = untrack(() =>
      session.enter((params.get("story") as StoryId | null) ?? null),
    );
    void readLibrary();
    if (!held && !readOnly) void pickFirst();
  });
  onDestroy(() => {
    alive = false;
    session.leave();
  });

  const targetError = $derived((storyError ?? shelfError) as AppError | null);
</script>

{#if readOnly}
  <div class="notice"><ViewStateNotice state="read_only" /></div>
{/if}
{#if work.preview !== null && work.split !== null}
  <ImportManuscript
    bind:this={form}
    preview={work.preview}
    split={work.split}
    edits={work.edits}
    target={work.target}
    {stories}
    {story}
    {language}
    reading={work.reading}
    problem={work.error ? messageOf(work.error, work.errorPaths) : null}
    changed={work.changed}
    running={jobActive(work.job)}
    {readOnly}
    targetProblem={targetError && messageOf(targetError)}
    onsplit={(split: FileImportSplit) => session.setSplit(split)}
    ondropblank={(drop: boolean) => session.setDropBlank(drop)}
    onedit={(edits: ManuscriptEdits) => session.edit(edits)}
    ontarget={(change: Partial<TargetForm>) => session.setTarget(change)}
    onretarget={() => {
      if (stories === null) void readLibrary();
      attempt += 1;
    }}
    onpick={() => void session.pick()}
    onimport={(order: ManuscriptOrder) => session.start(order)}
    {onback}
  />
{:else}
  <Pane title={t("transfer.manuscript.title")}>
    <p>{t("transfer.manuscript.lead")}</p>
    {#if work.reading}
      <LoadingState />
    {:else if work.error}
      <p class="error" role="alert">
        {messageOf(work.error, work.errorPaths)}
      </p>
    {/if}
    {#snippet actions()}
      <Button label={t("settings.common.cancel")} onclick={onback} />
      <Button
        variant="primary"
        label={t("transfer.manuscript.choose_other")}
        disabled={readOnly}
        busy={work.reading}
        onclick={() => void session.pick()}
      />
    {/snippet}
  </Pane>
{/if}
{#if work.job}
  <JobCard
    job={work.job}
    doneStatus=""
    runningStatus={t("transfer.manuscript.running", {
      count: work.job.item_count,
    })}
    stoppedMessage={() => t("transfer.manuscript.cancelled")}
    mapError={jobError}
    blocked={readOnly}
    onaction={() => {
      if (work.job?.checkError) session.checkAgain();
      else form?.submit();
    }}
    oncancel={() => void session.cancel()}
    onclose={() => session.dismiss()}
  />
{/if}

<style>
  .notice {
    margin-block-end: var(--space-4);
  }

  .error {
    color: var(--color-error);
  }
</style>
