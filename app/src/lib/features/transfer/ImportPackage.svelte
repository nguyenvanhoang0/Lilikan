<!-- Nhập gói Lilikan (phiếu P-B85; B4 mục 4, 5, 7): xem trước, chọn cách xử lý mục trùng, rồi thẻ việc nền. Màn chỉ
     nhận dữ liệu và hàm xử lý qua props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import ConflictTable from "./ConflictTable.svelte";
  import JobCard from "./JobCard.svelte";
  import { dayAndClock } from "./labels";
  import Pane from "./Pane.svelte";
  import {
    applyToAll,
    importRequest,
    nothingNew,
    type Choices,
    type ImportChoice,
    type ImportItem,
    type ImportPreview,
    type ImportRequest,
    type FocusHandle,
    type MapTransferError,
    type TransferError,
    type TransferJob,
  } from "./transfer";

  interface Props {
    // Trống khi đang kiểm gói.
    preview: ImportPreview | null;
    situation: ViewState;
    job: TransferJob | null;
    mapError: MapTransferError;
    onimport: (request: ImportRequest) => void;
    // Chọn gói khác thay gói đang xem.
    onpick: () => void;
    // Kiểm lại gói đang xem.
    onrecheck: () => void;
    oncancel: () => void;
    // Đóng thẻ của việc chưa xong; màn ở lại với các lựa chọn.
    ondismiss: () => void;
    onretry: () => void;
    onback: () => void;
  }

  let {
    preview,
    situation,
    job,
    mapError,
    onimport,
    onpick,
    onrecheck,
    oncancel,
    ondismiss,
    onretry,
    onback,
  }: Props = $props();

  let step = $state<"preview" | "resolve">("preview");
  let choices = $state.raw<Choices>({});
  // Lựa chọn vừa áp cho tất cả; đổi riêng một mục thì không còn đúng nên bỏ chọn.
  let applied = $state<ImportChoice | "">("");
  let pane = $state<FocusHandle>();
  let card = $state<FocusHandle>();

  const blocked = $derived(situation === "read_only" || situation === "busy");
  const empty = $derived(preview !== null && nothingNew(preview));
  const collisions = $derived(
    preview?.items.filter((item) => item.collides).length ?? 0,
  );
  const counts = $derived(
    preview
      ? ([
          ["new", preview.new_count],
          ["same", preview.same_count],
          ["differs", preview.items.length - collisions],
          ["collides", collisions],
        ] as const)
      : [],
  );

  async function show(next: typeof step): Promise<void> {
    step = next;
    await tick();
    pane?.focus();
  }

  function applyAll(choice: ImportChoice | ""): void {
    if (choice === "" || !preview) return;
    choices = applyToAll(preview.items, choices, choice);
    applied = choice;
  }

  function choose(item: ImportItem, choice: ImportChoice): void {
    choices = { ...choices, [item.id]: choice };
    applied = "";
  }

  async function submit(): Promise<void> {
    if (!preview) return;
    onimport(importRequest(preview, choices));
    await tick();
    card?.focus();
  }

  async function close(): Promise<void> {
    if (job?.phase === "done") {
      onback();
      return;
    }
    ondismiss();
    await tick();
    pane?.focus();
  }

  function act(action: TransferError["action"]): void {
    if (action === "retry") {
      void submit();
    } else if (action === "review") {
      onrecheck();
      void show("preview");
    } else if (action === "choose") {
      choices = {};
      applied = "";
      onpick();
      void show("preview");
    } else {
      void close();
    }
  }
</script>

{#snippet partial(parts: readonly string[])}
  {#if parts.length > 0}
    <p class="partial">
      {t("transfer.import.partial", { parts: parts.join(", ") })}
    </p>
  {/if}
{/snippet}

<div class="view">
  <ViewStateNotice state={situation} {onretry} onreopen={onretry} />
  {#if situation !== "locked"}
    <!-- Khi đã có việc, khung giữ nguyên để đối chiếu nhưng không đổi được. -->
    <fieldset disabled={job !== null}>
      {#if preview === null}
        <Pane bind:this={pane} title={t("transfer.import.preview_title")}>
          <LoadingState label={t("settings.job.verifying")} />
          {#snippet actions()}
            <Button label={t("settings.common.cancel")} onclick={onback} />
          {/snippet}
        </Pane>
      {:else if empty}
        <Pane bind:this={pane} title={t("transfer.import.nothing_new")}>
          <p>{t("transfer.import.nothing_new_text")}</p>
          {@render partial(preview.unsupported)}
          {#snippet actions()}
            <Button
              variant="primary"
              label={t("settings.common.close")}
              onclick={onback}
            />
          {/snippet}
        </Pane>
      {:else if step === "preview"}
        <Pane bind:this={pane} title={t("transfer.import.preview_title")}>
          <p>
            <strong>{preview.file_name}</strong>
            {t("transfer.import.not_written")}
          </p>
          <dl>
            <dt>{t("transfer.import.scope")}</dt>
            <dd>
              {t("transfer.import.scope_story", { title: preview.story_title })}
            </dd>
            <dt>{t("transfer.import.point")}</dt>
            <dd>
              {t("transfer.import.point_text", {
                point: preview.commit_seq,
                date: dayAndClock(preview.created_ms),
              })}
            </dd>
            {#if preview.missing_links > 0}
              <dt>{t("transfer.import.missing")}</dt>
              <dd>
                {t("transfer.import.missing_links", {
                  count: preview.missing_links,
                })}
              </dd>
            {/if}
          </dl>
          <ul class="stats">
            {#each counts as [kind, count] (kind)}
              <li>
                <strong>{count}</strong>
                {t(`transfer.import.count.${kind}`)}
              </li>
            {/each}
          </ul>
          {@render partial(preview.unsupported)}
          {#snippet actions()}
            <Button label={t("settings.common.cancel")} onclick={onback} />
            {#if preview.items.length > 0}
              <Button
                variant="primary"
                label={t("transfer.import.next")}
                onclick={() => void show("resolve")}
              />
            {:else}
              <Button
                variant="primary"
                label={t("transfer.import.submit")}
                disabled={blocked}
                onclick={() => void submit()}
              />
            {/if}
          {/snippet}
        </Pane>
      {:else}
        <Pane
          bind:this={pane}
          wide
          title={t("transfer.import.resolve_title", {
            count: preview.items.length,
          })}
        >
          {#snippet aside()}
            <div class="apply">
              <span aria-hidden="true">{t("transfer.import.apply_all")}</span>
              <SegmentedControl
                label={t("transfer.import.apply_all")}
                options={(["keep_local", "take_incoming", "copy"] as const).map(
                  (value) => ({
                    value,
                    label: t(`transfer.import.apply_all.${value}`),
                  }),
                )}
                value={applied}
                onchange={applyAll}
              />
            </div>
          {/snippet}
          <ConflictTable items={preview.items} {choices} onchoose={choose} />
          <p class="note">
            {t(
              preview.same_count > 0
                ? "transfer.import.note_same"
                : "transfer.import.note",
              { count: preview.same_count },
            )}
          </p>
          {#snippet actions()}
            <Button
              label={t("settings.common.back")}
              onclick={() => void show("preview")}
            />
            <Button
              variant="primary"
              label={t("transfer.import.submit")}
              disabled={blocked}
              onclick={() => void submit()}
            />
          {/snippet}
        </Pane>
      {/if}
    </fieldset>
  {/if}
</div>

{#if job && situation !== "locked"}
  <JobCard
    bind:this={card}
    {job}
    doneStatus={t("transfer.import.done", { count: job.item_count })}
    stoppedMessage={(message: string) =>
      t("transfer.import.stopped", { message })}
    {mapError}
    {blocked}
    onaction={act}
    {oncancel}
    onclose={() => void close()}
  />
{/if}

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

  dl {
    display: grid;
    /* Cột nhãn 170 px của B4 `.kv`. */
    grid-template-columns: calc(var(--space-7) * 3 + var(--space-5)) minmax(
        0,
        1fr
      );
    gap: var(--space-2) var(--space-3);
    margin: var(--space-2) 0 0;
  }

  dt {
    color: var(--color-text-muted);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-2);
    margin: var(--space-3) 0 0;
    padding: 0;
    list-style: none;
  }

  .stats li {
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .stats strong {
    display: block;
    color: var(--color-text);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-writing);
  }

  p.partial {
    margin: var(--space-3) 0 0;
  }

  .apply {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  /* `fieldset` chặn ô chọn; nhãn mờ đi để thấy là chưa đổi được. */
  fieldset:disabled :global([role="radiogroup"]) {
    opacity: 0.6;
  }

  fieldset:disabled :global([role="radiogroup"] label) {
    cursor: default;
  }

  @media (width < 840px) {
    dl {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-1);
    }

    dd {
      margin-block-end: var(--space-2);
    }

    .stats {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
