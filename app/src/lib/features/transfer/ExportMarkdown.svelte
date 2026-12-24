<!-- Xuất Markdown (phiếu P-B85; B4 mục 6, 7): chọn phạm vi và thư mục, thẻ việc nền, rồi kết quả. Màn chỉ nhận dữ liệu
     và hàm xử lý qua props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import JobCard from "./JobCard.svelte";
  import { middlePath } from "./labels";
  import Pane from "./Pane.svelte";
  import {
    asksToReplace,
    type ExportEntry,
    type ExportRequest,
    type ExportResult,
    type ExportScope,
    type ExportStory,
    type FocusHandle,
    type MapTransferError,
    type TransferError,
    type TransferJob,
  } from "./transfer";

  interface Props {
    stories: readonly ExportStory[];
    // Chỗ chọn sẵn khi mở màn; tác giả đổi sau đó.
    initial: Pick<ExportRequest, "story_id" | "scope" | "entry_id">;
    directory: string | null;
    situation: ViewState;
    job: TransferJob | null;
    result: ExportResult | null;
    mapError: MapTransferError;
    onexport: (request: ExportRequest) => void;
    onpickdirectory: () => void;
    oncancel: () => void;
    // Đóng thẻ việc nền; kết quả đã có thì vẫn giữ.
    ondismiss: () => void;
    onretry: () => void;
    onback: () => void;
  }

  let {
    stories,
    initial,
    directory,
    situation,
    job,
    result,
    mapError,
    onexport,
    onpickdirectory,
    oncancel,
    ondismiss,
    onretry,
    onback,
  }: Props = $props();

  const SHOWN_FILES = 2;

  let storyId = $state(untrack(() => initial.story_id));
  let scope = $state<ExportScope>(untrack(() => initial.scope));
  let picked = $state(untrack(() => initial.entry_id));
  let includeArchived = $state(false);
  let pane = $state<FocusHandle>();
  let card = $state<FocusHandle>();

  const blocked = $derived(situation === "read_only" || situation === "busy");
  const story = $derived(stories.find(({ id }) => id === storyId));
  const entries = $derived.by((): readonly ExportEntry[] => {
    if (scope === "volume") return story?.volumes ?? [];
    return scope === "chapter" ? (story?.chapters ?? []) : [];
  });
  // Đổi Truyện hay phạm vi thì mục cũ không còn trong danh sách: lấy mục đầu.
  const entry = $derived(
    entries.find(({ id }) => id === picked) ?? entries[0] ?? null,
  );
  const ready = $derived(
    !blocked && directory !== null && (scope === "story" || entry !== null),
  );
  const asking = $derived(asksToReplace(job?.error));
  // Đang hỏi thay tệp thì hộp đã chặn trang; nút «Xuất» phải còn nhận lại focus khi đóng hộp.
  const locked = $derived(job !== null && !asking);
  const options = (list: readonly ExportEntry[]) =>
    list.map(({ id, label }) => ({ value: id, label }));

  async function submit(replaceExisting = false): Promise<void> {
    if (directory === null) return;
    onexport({
      story_id: storyId,
      scope,
      entry_id: scope === "story" ? null : (entry?.id ?? null),
      include_archived: includeArchived,
      replace_existing: replaceExisting,
      directory,
    });
    await tick();
    card?.focus();
  }

  async function dismiss(): Promise<void> {
    ondismiss();
    await tick();
    pane?.focus();
  }

  // Bảng lỗi chỉ có một nút cho mỗi mã; ở màn này nút chọn nào cũng là chọn thư mục đích.
  function act(action: TransferError["action"]): void {
    if (action === "retry") {
      void submit();
      return;
    }
    if (action === "choose") onpickdirectory();
    void dismiss();
  }
</script>

<div class="view">
  <ViewStateNotice state={situation} {onretry} onreopen={onretry} />
  {#if situation === "loading"}
    <LoadingState />
  {:else if situation !== "locked"}
    {#if result}
      <Pane
        bind:this={pane}
        title={t("transfer.export.done", { count: result.files.length })}
      >
        <p title={result.directory}>{middlePath(result.directory)}</p>
        <p>
          {#each result.files.slice(0, SHOWN_FILES) as file, index (file)}
            {#if index > 0}·{/if}
            <code>{file}</code>
          {/each}
          {#if result.files.length > SHOWN_FILES}…{/if}
        </p>
        {#if result.truncated}
          <p class="note">{t("studio.export.truncated_names")}</p>
        {/if}
        {#snippet actions()}
          <Button label={t("settings.common.close")} onclick={onback} />
        {/snippet}
      </Pane>
    {:else}
      <!-- Khi đã có việc, biểu mẫu giữ nguyên để đối chiếu nhưng không đổi được. -->
      <fieldset disabled={locked}>
        <Pane bind:this={pane} title={t("transfer.export.title")}>
          <p>{t("transfer.export.lead")}</p>
          <div class="field">
            <span class="label">{t("transfer.export.story")}</span>
            <div class="control dropdown">
              <Dropdown
                label={t("transfer.export.story")}
                options={options(stories)}
                bind:value={storyId}
                disabled={locked}
              />
            </div>
          </div>
          <div class="field">
            <span class="label">{t("transfer.export.scope")}</span>
            <SegmentedControl
              label={t("transfer.export.scope_label")}
              options={(["chapter", "volume", "story"] as const).map(
                (value) => ({ value, label: t(`transfer.export.${value}`) }),
              )}
              value={scope}
              onchange={(value: ExportScope) => (scope = value)}
            />
          </div>
          {#if scope !== "story"}
            <div class="field">
              <span class="label">{t(`transfer.export.${scope}`)}</span>
              {#if entry}
                <div class="control dropdown">
                  <Dropdown
                    label={t(`transfer.export.${scope}`)}
                    options={options(entries)}
                    value={entry.id}
                    onchange={(value: string) => (picked = value)}
                    disabled={locked}
                  />
                </div>
              {:else}
                <span role="status">{t(`transfer.export.empty.${scope}`)}</span>
              {/if}
            </div>
          {/if}
          <div class="field">
            <span class="label">{t("transfer.export.version")}</span>
            <span>{t("transfer.export.version_text")}</span>
          </div>
          <div class="field">
            <span class="label">{t("transfer.export.archived")}</span>
            <Checkbox
              label={t("transfer.export.include_archived")}
              bind:checked={includeArchived}
              disabled={locked}
            />
          </div>
          <div class="field">
            <span class="label">{t("transfer.export.destination")}</span>
            <span class="path" title={directory} data-path>
              {directory === null
                ? t("transfer.export.no_destination")
                : middlePath(directory)}
            </span>
            <Button
              label={t("transfer.export.choose")}
              onclick={onpickdirectory}
            />
          </div>
          {#snippet actions()}
            <Button label={t("settings.common.cancel")} onclick={onback} />
            <Button
              variant="primary"
              label={t("transfer.export.submit")}
              disabled={!ready}
              onclick={() => void submit()}
            />
          {/snippet}
        </Pane>
      </fieldset>
    {/if}
  {/if}
</div>

{#if job && !asking && situation !== "locked"}
  <JobCard
    bind:this={card}
    {job}
    doneStatus={t("studio.export.job_done", { count: job.item_count })}
    {mapError}
    {blocked}
    onaction={act}
    {oncancel}
    onclose={() => void dismiss()}
  />
{/if}

<Dialog
  open={asking}
  title={t("studio.export.replace_title")}
  oncancel={ondismiss}
>
  <p>{t("studio.export.replace_description")}</p>
  {#snippet footer()}
    <Button label={t("studio.export.keep_old")} onclick={ondismiss} />
    <Button
      variant="primary"
      label={t("studio.export.replace_confirm")}
      onclick={() => void submit(true)}
    />
  {/snippet}
</Dialog>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  fieldset {
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .field {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    margin-block-start: var(--space-3);
  }

  /* Cột nhãn 130 px của B4 `.fld`. */
  .label {
    flex: 0 0 calc(var(--space-6) * 4);
    color: var(--color-text-muted);
  }

  .control {
    flex: 1;
    min-inline-size: 0;
  }

  /* Nhãn đã ở cột trái nên không lặp trong nút; nút vẫn mang nhãn làm tên truy cập. */
  .dropdown :global(.trigger) {
    inline-size: 100%;
  }

  .dropdown :global(.trigger > .label) {
    display: none;
  }

  .dropdown :global(.trigger > .value) {
    flex: 1;
    text-align: start;
  }

  .path {
    flex: 1;
    box-sizing: border-box;
    min-inline-size: 0;
    overflow: hidden;
    padding: calc(var(--space-1) + var(--border-width)) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  code {
    padding: var(--border-width) var(--space-1);
    border-radius: var(--space-1);
    background: var(--color-bg);
    font-size: var(--font-size-label);
  }

  fieldset:disabled :global([role="radiogroup"]) {
    opacity: 0.6;
  }

  fieldset:disabled :global([role="radiogroup"] label) {
    cursor: default;
  }

  @media (width < 840px) {
    .label {
      flex-basis: 100%;
    }
  }
</style>
