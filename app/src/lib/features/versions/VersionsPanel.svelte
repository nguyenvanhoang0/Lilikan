<!--
  Cột Phiên bản (phiếu P-B82; A24 mục 2 `.vcol`). Lấp đầy cột của ray công cụ hoặc cửa sổ lớn, không tự đặt bề rộng.
  Chỉ nhận dữ liệu và hàm xử lý qua props; tên «Phiên bản» là đầu bảng của ray.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { CheckpointInfo } from "../../types/gen/CheckpointInfo";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import type { VerListRes } from "../../types/gen/VerListRes";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { trackTitleEdit } from "../../ui/basic/title-edits";
  import DayMarks from "./DayMarks.svelte";
  import CreateVersionDialog from "./CreateVersionDialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    createdText,
    markNames,
    shortMoment,
    versionLabel,
    versionName,
    versionNumber,
    dayMonth,
  } from "./labels";
  import type { UnsavedName, VersionCreation } from "./live-versions.svelte";
  import type { PublishedVersion } from "./published";
  import type { OpenedRow } from "./return-focus";
  import SetMainDialog from "./SetMainDialog.svelte";
  import {
    canSetMain,
    hasDayMarks,
    lastEdited,
    newestFirst,
    nextVersionNo,
    sessionMarks,
    workingVersionId,
    type DayMarkActions,
  } from "./version-book";

  interface Props {
    list: VerListRes;
    docTitle: string;
    situation: ViewState;
    // Trang chứa cột đã có dải báo tình trạng kho thì cột không vẽ lại.
    showNotice?: boolean;
    // Số chỗ gắn sẽ dò lại khi đổi bản chính.
    impact?: { readonly notes: number; readonly scenes: number };
    // Phiên bản đã biết là không còn.
    gone: ReadonlySet<string>;
    // Hàng nhận focus khi vừa đóng trang so sánh.
    returnTo?: OpenedRow;
    // Bản sẽ được chép khi tạo; không có thì là bản đang viết.
    source?: DocVersionInfo;
    // Các phiên bản đang mở dòng «Các mốc».
    expanded?: SvelteSet<string>;
    oncreate: () => VersionCreation;
    // Có thì đổi được tên ngay ở hàng, bằng F2 hay ⋯. Tên trống thì là `null`; `false` là chưa ghi được.
    onrename?: (versionId: string, label: string | null) => Promise<boolean>;
    // Tên vừa ghi lỗi ở hộp Tạo phiên bản: ô đổi tên của hàng đó mở sẵn.
    unsavedName?: UnsavedName;
    // Có thì hàng của bản không đang viết có «Viết bản này».
    onwork?: (versionId: string) => void;
    // `null` là để bản chính tự theo bản viết gần nhất.
    onsetmain: (versionId: string | null) => void;
    onopen: (versionId: string) => void;
    oncompare: (versionId: string) => void;
    // Vì sao chưa ghi được dù kho ghi được, như bài đang ở khung chỉ đọc.
    blocked?: string;
    // Đang ghi một lượt khác.
    writing?: boolean;
    // Có thì mỗi phiên bản có dòng «Các mốc».
    onopenmark?: (mark: CheckpointInfo) => void;
    // Lần đăng của từng phiên bản, và cách mở đúng mốc đã đăng.
    published?: ReadonlyMap<string, PublishedVersion>;
    onopenpublished?: (versionId: string, mark: PublishedVersion) => void;
    // Có thì «Các mốc» có thêm nhóm «24 giờ qua».
    dayActions?: DayMarkActions;
  }

  let {
    list,
    docTitle,
    situation,
    showNotice = true,
    impact,
    gone,
    returnTo,
    source,
    expanded = new SvelteSet(),
    oncreate,
    onrename,
    unsavedName,
    onwork,
    onsetmain,
    onopen,
    oncompare,
    blocked,
    writing = false,
    onopenmark,
    published,
    onopenpublished,
    dayActions,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let creating = $state(false);
  let settingMain = $state(false);
  let target = $state.raw<DocVersionInfo>();

  const readOnly = $derived(
    situation === "read_only" ||
      situation === "busy" ||
      situation === "locked" ||
      blocked !== undefined ||
      writing,
  );
  const versions = $derived(newestFirst(list));
  const workingId = $derived(workingVersionId(list));
  const working = $derived(
    versions.find((item) => item.version_id === workingId),
  );
  const copied = $derived(source ?? working);
  // Một phiên bản: có mốc thì chỉ tới mốc; không lưu được thì không khuyên lưu.
  const emptyKey = $derived(
    onopenmark &&
      versions.some(
        ({ version_id }) =>
          sessionMarks(list, version_id).length > 0 ||
          (dayActions && hasDayMarks(list, version_id)),
      )
      ? "versions.panel.single"
      : readOnly && !writing
        ? "versions.panel.empty_read_only"
        : "versions.panel.empty",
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

  // Như `submitMain`: mục ⋯ vừa bấm biến mất cùng lượt ghi.
  async function followLast(versionId: string): Promise<void> {
    await tick();
    root?.querySelector<HTMLElement>(`[data-version="${versionId}"]`)?.focus();
    onsetmain(null);
  }

  // Phiên bản đang sửa tên tại hàng, và tên đang gõ.
  let renaming = $state<string>();
  let draftName = $state("");
  // Lượt ghi tên đang chạy: gọi thêm thì chờ chung, không gửi hai lần.
  let savingName = $state.raw<Promise<boolean>>();
  // Tên vừa ghi lỗi. Ô còn mở; «Thử lại» ở dải báo ghi được tên đó thì ô đóng.
  let failedName = $state<string>();

  async function startRename(version: DocVersionInfo): Promise<void> {
    if (!onrename || readOnly || gone.has(version.version_id)) return;
    await editName(version.version_id, versionLabel(version));
  }

  async function editName(id: string, name: string, failed?: string) {
    draftName = name;
    failedName = failed;
    renaming = id;
    // Menu ⋯ trả focus về nút của nó khi đóng, nên đợi xong mới vào ô.
    await tick();
    globalThis.requestAnimationFrame(() => {
      const field = root?.querySelector<HTMLInputElement>("[data-rename]");
      field?.focus();
      field?.select();
    });
  }

  // Ghi lỗi thì giữ ô và chữ đã gõ, như `EditableTitle`. `true` là ô đã đóng.
  function saveName(): Promise<boolean> {
    return (savingName ??= sendName().finally(() => (savingName = undefined)));
  }

  async function sendName(): Promise<boolean> {
    const id = renaming;
    const version = versions.find(({ version_id }) => version_id === id);
    const label = draftName.trim();
    if (id && version && !readOnly && label !== versionLabel(version)) {
      if ((await onrename?.(id, label || null)) === false) {
        failedName = label;
        return false;
      }
    }
    if (renaming === id) renaming = undefined;
    return true;
  }

  $effect(() => {
    if (!unsavedName) return;
    const { versionId, name } = unsavedName;
    untrack(() => void editName(versionId, name, name));
  });

  // Cổng chờ lưu của cửa sổ: rời màn hay đóng cửa sổ thì ghi tên trước (phiếu P-F95, ca 4c).
  $effect(() => {
    if (renaming !== undefined) return trackTitleEdit(saveName);
  });
  $effect(() => {
    const version = versions.find(({ version_id }) => version_id === renaming);
    if (version && failedName === versionLabel(version)) renaming = undefined;
  });

  function leaveName(event: FocusEvent): void {
    // Hộp hỏi vừa mở vì tên này chưa ghi được: đừng gửi lại.
    const { ownerDocument } = event.currentTarget as HTMLElement;
    if (failedName === draftName.trim()) return;
    // Cửa sổ mất focus thì ô vẫn là phần tử đang chọn.
    if (ownerDocument.activeElement === event.currentTarget) return;
    void saveName();
  }

  async function onrenamekey(
    event: KeyboardEvent,
    version: DocVersionInfo,
  ): Promise<void> {
    if (isComposing(event)) return;
    if (event.key !== "Enter" && event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Enter") {
      if (!(await saveName())) return;
    } else if (savingName) return;
    else renaming = undefined;
    await tick();
    const { activeElement, body } = globalThis.document;
    if (activeElement === body) rowOf(version.version_id)?.focus();
  }

  function onrowkey(event: KeyboardEvent, version: DocVersionInfo): void {
    if (event.key !== "F2" || isComposing(event) || renaming !== undefined)
      return;
    event.preventDefault();
    void startRename(version);
  }

  const menuOf = (version: DocVersionInfo) => [
    ...(onrename
      ? [
          {
            id: "rename",
            label: t("versions.panel.rename"),
            disabled: readOnly || gone.has(version.version_id),
          },
        ]
      : []),
    ...(!list.main_auto && version.version_id === list.main_version_id
      ? [
          {
            id: "auto",
            label: t("versions.panel.main_follow"),
            disabled: readOnly,
          },
        ]
      : []),
  ];

  // Nút vừa bấm biến mất cùng lượt ghi: để focus ở hàng như `submitMain`.
  async function workOn(versionId: string): Promise<void> {
    rowOf(versionId)?.focus();
    await run((id) => onwork?.(id), versionId);
  }

  // «Đã đăng 01/12, đã gỡ · 3 lần đăng».
  function publishedLine(mark: PublishedVersion): string {
    const { publishedUtcMs, removed, count } = mark;
    let line =
      publishedUtcMs === null
        ? t("versions.published.undated")
        : t("versions.published.line", { day: dayMonth(publishedUtcMs) });
    if (removed) line = t("versions.published.removed", { line });
    return count > 1 ? t("versions.published.count", { line, count }) : line;
  }

  const rowOf = (versionId: string) =>
    root?.querySelector<HTMLElement>(`[data-version="${versionId}"]`);

  function askMain(version: DocVersionInfo): void {
    target = version;
    settingMain = true;
  }
</script>

<div class="versions" bind:this={root}>
  {#if showNotice}<ViewStateNotice state={situation} />{/if}
  {#if situation === "loading"}
    <LoadingState />
  {:else}
    {#if blocked}<p class="empty" role="status">{blocked}</p>{/if}
    <div class="create">
      <Button
        variant="primary"
        label={t("versions.panel.create")}
        disabled={readOnly}
        onclick={() => (creating = true)}
      />
    </div>
    {#if versions.length < 2}
      <p class="empty">{t(emptyKey)}</p>
    {/if}
    <ul aria-label={t("versions.panel.title")}>
      {#each versions as version (version.version_id)}
        {@const id = version.version_id}
        {@const current = id === workingId}
        {@const missing = gone.has(id)}
        {@const edited = lastEdited(list, id)}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions (F2 đổi tên từ bất cứ nút nào của hàng; ⋯ vẫn có lệnh riêng.) -->
        <li
          data-version={id}
          class:current
          tabindex="-1"
          aria-current={current || undefined}
          onkeydown={(event) => onrowkey(event, version)}
        >
          <div class="head">
            {#if renaming === id}
              <input
                data-rename
                aria-label={t("versions.panel.rename_label", {
                  version: versionNumber(version),
                })}
                bind:value={draftName}
                readonly={savingName !== undefined}
                onkeydown={(event) => void onrenamekey(event, version)}
                onblur={leaveName}
              />
            {:else}
              <b>{versionName(version)}</b>
            {/if}
            <!-- Hai nhãn là hai phần riêng của hàng: gộp lại thì phông rộng đẩy cả cụm xuống, thành ba dòng (P-F69). -->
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
            {#if menuOf(version).length > 0}
              <MenuButton
                items={menuOf(version)}
                label={t("versions.panel.menu", {
                  version: versionNumber(version),
                })}
                variant="quiet"
                onselect={(item) =>
                  void (item === "rename"
                    ? startRename(version)
                    : followLast(id))}
              >
                ⋯
              </MenuButton>
            {/if}
          </div>
          <small>
            {createdText(version)}
            {#if edited !== undefined}
              · {t("versions.panel.edited", { time: shortMoment(edited) })}
            {/if}
          </small>
          {#if missing}
            <p class="gone" role="status" tabindex="-1" data-gone>
              {t("versions.panel.gone")}
            </p>
          {/if}
          {#if published?.has(id)}
            {@const mark = published.get(id)!}
            <div class="published" data-command="published">
              {#if mark.publishedUtcMs === null}
                <small>{publishedLine(mark)}</small>
              {/if}
              <Button
                label={mark.publishedUtcMs === null
                  ? t("versions.published.open", {
                      version: versionNumber(version),
                    })
                  : publishedLine(mark)}
                onclick={() => onopenpublished?.(id, mark)}
              />
            </div>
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
            {#if onwork && !current}
              <span data-command="work">
                <Button
                  label={t("versions.panel.write_here")}
                  disabled={readOnly || missing}
                  onclick={() => void workOn(id)}
                />
              </span>
            {/if}
          </div>
          {#if onopenmark}
            {@const marks = sessionMarks(list, id)}
            {@const names = markNames(version, marks)}
            {@const day = dayActions && hasDayMarks(list, id) && dayActions}
            {#if marks.length > 0 || day}
              <button
                type="button"
                class="toggle"
                aria-expanded={expanded.has(id)}
                onclick={() =>
                  expanded.has(id) ? expanded.delete(id) : expanded.add(id)}
              >
                <span aria-hidden="true">{expanded.has(id) ? "▾" : "▸"}</span>
                {marks.length > 0
                  ? t("versions.marks.count", { count: marks.length })
                  : t("versions.marks.title")}
              </button>
              {#if expanded.has(id)}
                {#if day}
                  <DayMarks {list} {version} {gone} {expanded} actions={day} />
                {/if}
                <ul class="marks">
                  {#each marks as mark (mark.checkpoint_id)}
                    {@const name = names.get(mark.checkpoint_id) ?? ""}
                    <li data-command={mark.checkpoint_id}>
                      <button
                        type="button"
                        aria-label={t("versions.marks.open", { name })}
                        onclick={() => onopenmark(mark)}
                      >
                        {name}
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}
            {/if}
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

{#if copied}
  <CreateVersionDialog
    bind:open={creating}
    {readOnly}
    {docTitle}
    source={copied}
    sourceWorking={copied === working}
    nextNumber={nextVersionNo(list)}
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
    gap: var(--space-2);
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
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .toggle,
  .marks button {
    min-block-size: 24px;
    padding: 0 var(--space-1);
    border: 0;
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    text-align: start;
    cursor: pointer;
  }

  .toggle:hover,
  .marks button:hover {
    background: var(--color-selected);
  }

  .toggle:focus-visible,
  .marks button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .marks {
    gap: 0;
    padding-inline-start: var(--space-4);
  }

  .marks li {
    padding: 0;
    border: 0;
    background: transparent;
  }

  .current {
    border-color: var(--color-accent);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--space-2);
  }

  /* Nút ⋯ không làm hàng tên cao thêm. */
  .head :global(.trigger) {
    block-size: var(--space-5);
    margin-inline-start: auto;
  }

  b {
    font-weight: var(--font-weight-strong);
    overflow-wrap: anywhere;
  }

  input {
    flex: 1;
    min-inline-size: 0;
    padding: 0 var(--space-1);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    /* Lấn phần đệm phải còn trống của hàng, để hai lệnh đọc vẫn chung dòng khi cột có thanh cuộn. */
    margin-inline-end: calc(-1 * var(--space-2));
  }

  .actions span {
    display: flex;
    max-inline-size: 100%;
  }

  /* «Mở ở khung Phụ» và «So sánh» chung một dòng ở bề rộng mặc định của cột (A24 `.vcol`). */
  .actions :global(button) {
    padding-inline: var(--space-2);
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

  .published {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
