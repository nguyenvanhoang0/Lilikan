<!--
  Cột Phiên bản (phiếu P-B82; A24 mục 2 `.vcol`). Lấp đầy cột của ray công cụ hoặc cửa sổ lớn, không tự đặt bề rộng.
  Chỉ nhận dữ liệu và hàm xử lý qua props; tên «Phiên bản» là đầu bảng của ray.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import type { VerListRes } from "../../types/gen/VerListRes";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import CreateVersionDialog from "./CreateVersionDialog.svelte";
  import { createdText, versionName } from "./labels";
  import type { OpenedRow } from "./return-focus";
  import SetMainDialog from "./SetMainDialog.svelte";
  import { canSetMain, newestFirst, workingVersionId } from "./version-book";

  interface Props {
    list: VerListRes;
    docTitle: string;
    situation: ViewState;
    // Số chỗ gắn sẽ dò lại khi đổi bản chính.
    impact: { readonly notes: number; readonly scenes: number };
    // Phiên bản đã biết là không còn.
    gone: ReadonlySet<string>;
    // Hàng nhận focus khi vừa đóng trang so sánh.
    returnTo?: OpenedRow;
    // Tên trống thì là `null`.
    oncreate: (label: string | null) => void;
    onsetmain: (versionId: string) => void;
    onopen: (versionId: string) => void;
    oncompare: (versionId: string) => void;
  }

  let {
    list,
    docTitle,
    situation,
    impact,
    gone,
    returnTo,
    oncreate,
    onsetmain,
    onopen,
    oncompare,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let creating = $state(false);
  let settingMain = $state(false);
  let target = $state.raw<DocVersionInfo>();

  const readOnly = $derived(
    situation === "read_only" || situation === "busy" || situation === "locked",
  );
  const versions = $derived(newestFirst(list));
  const workingId = $derived(workingVersionId(list));
  const working = $derived(
    versions.find((item) => item.version_id === workingId),
  );

  onMount(() => {
    if (!returnTo) return;
    const { versionId, command } = returnTo;
    const button = root?.querySelector<HTMLElement>(
      `[data-version="${versionId}"] [data-command="${command}"] button`,
    );
    button?.focus();
    button?.scrollIntoView({ block: "nearest" });
  });

  // Mốc không còn thì nút của hàng tắt đi; focus sang câu báo để không rơi mất.
  async function run(
    action: (versionId: string) => void,
    versionId: string,
  ): Promise<void> {
    action(versionId);
    await tick();
    if (gone.has(versionId))
      root
        ?.querySelector<HTMLElement>(
          `[data-version="${versionId}"] [data-gone]`,
        )
        ?.focus();
  }

  // Đặt xong thì nút đã mở hộp biến mất: để focus ở hàng, trước khi thông báo hiện, để Hoàn tác xong còn chỗ về.
  async function submitMain(versionId: string): Promise<void> {
    await tick();
    root?.querySelector<HTMLElement>(`[data-version="${versionId}"]`)?.focus();
    await run(onsetmain, versionId);
  }

  function askMain(version: DocVersionInfo): void {
    target = version;
    settingMain = true;
  }
</script>

<div class="versions" bind:this={root}>
  <ViewStateNotice state={situation} />
  {#if situation === "loading"}
    <LoadingState />
  {:else}
    <div class="create">
      <Button
        variant="primary"
        label={t("versions.panel.create")}
        disabled={readOnly}
        onclick={() => (creating = true)}
      />
    </div>
    {#if versions.length < 2}
      <p class="empty">{t("versions.panel.empty")}</p>
    {/if}
    <ul aria-label={t("versions.panel.title")}>
      {#each versions as version (version.version_id)}
        {@const id = version.version_id}
        {@const current = id === workingId}
        {@const missing = gone.has(id)}
        <li
          data-version={id}
          class:current
          tabindex="-1"
          aria-current={current || undefined}
        >
          <b>{versionName(version)}</b>
          {#if current || id === list.main_version_id}
            <span class="tags">
              {#if id === list.main_version_id}
                <span class="tag">
                  {t(
                    list.main_auto
                      ? "versions.panel.main_auto"
                      : "versions.panel.main",
                  )}
                </span>
              {/if}
              {#if current}
                <span class="tag">{t("versions.panel.working")}</span>
              {/if}
            </span>
          {/if}
          <small>{createdText(version)}</small>
          {#if missing}
            <p class="gone" role="status" tabindex="-1" data-gone>
              {t("versions.panel.gone")}
            </p>
          {/if}
          <div class="actions">
            <span data-command="open">
              <Button
                label={t("versions.panel.open")}
                disabled={current || missing}
                onclick={() => void run(onopen, id)}
              />
            </span>
            <span data-command="compare">
              <Button
                label={t("versions.panel.compare")}
                disabled={current || missing}
                onclick={() => void run(oncompare, id)}
              />
            </span>
            {#if canSetMain(list, id)}
              <span data-command="main">
                <Button
                  label={t("versions.panel.set_main")}
                  disabled={readOnly || missing}
                  onclick={() => askMain(version)}
                />
              </span>
            {/if}
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</div>

{#if working}
  <CreateVersionDialog
    bind:open={creating}
    {readOnly}
    {docTitle}
    source={working}
    {oncreate}
  />
{/if}
{#if target}
  {@const { version_id } = target}
  <SetMainDialog
    bind:open={settingMain}
    {readOnly}
    {docTitle}
    version={target}
    {impact}
    onsubmit={() => void submitMain(version_id)}
  />
{/if}

<style>
  .versions {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    min-inline-size: 0;
    /* Viền focus của nút không bị vùng cuộn cắt. */
    padding-block: var(--space-1);
  }

  .create {
    display: flex;
    justify-content: flex-end;
  }

  .empty,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  p {
    margin: 0;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .current {
    border-color: var(--color-accent);
  }

  b {
    font-weight: var(--font-weight-strong);
    overflow-wrap: anywhere;
  }

  .tags,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .actions {
    margin-block-start: var(--space-1);
  }

  .actions span {
    display: flex;
    max-inline-size: 100%;
  }

  /* A24 `.vtag`. */
  .tag {
    padding: 0 var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  .gone {
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  li:focus-visible,
  .gone:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
