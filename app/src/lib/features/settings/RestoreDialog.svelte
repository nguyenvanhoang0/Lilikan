<script lang="ts">
  import { tick } from "svelte";
  import type {
    BackupGeneration,
    JobReceipt,
    LaterOutcome,
  } from "../../bridge/backup-commands";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import SelectionCards from "../../ui/basic/SelectionCards.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    backupDate,
    middlePath,
    journalResult,
    journalState,
    type RestoredVault,
  } from "./backup-text";
  import { laterParts } from "./later-writing";
  import {
    folderStamp,
    freeFolderName,
    joinFolder,
    shownPath,
    validFolderName,
  } from "./vault-path";
  import type { ReplaceTarget } from "./vault-damage.svelte";
  import RestoredDetails from "./RestoredDetails.svelte";
  import RestoredLater from "./RestoredLater.svelte";

  interface Props {
    open: boolean;
    generations: readonly BackupGeneration[];
    // Thư mục của các bản vừa phục hồi mà không đọc được (phiếu P-F88, ca 1): có nhãn và không được chọn sẵn.
    unreadable: ReadonlySet<string>;
    restored: RestoredVault | null;
    // Mở từ màn Chưa mở kho (phiếu P-E71): chữ không nhắc tới kho đang mở, và không có lối sao lưu.
    noVault?: boolean;
    backupDisabled?: boolean;
    // Thư mục sẽ chứa thư mục kho mới; rỗng thì hỏi lúc bấm «Phục hồi».
    parent: string | null;
    // Thư mục của các kho đã có trên máy, để tên gợi ý không trùng.
    taken: readonly string[];
    // Mở hộp chọn thư mục, trả rỗng khi tác giả hủy. Bên gọi giữ `parent`.
    onchoose: () => Promise<string | null>;
    onrestore: (
      generation: BackupGeneration,
      folder: string,
      includeLater: boolean,
    ) => void;
    onbackup?: () => void;
    // Gói nằm trong thư mục kho đang mất: nói cần nối lại thay vì «chưa có gói», và mở hộp nối lại.
    onrelink?: () => void;
    onopen: (folder: string) => void;
    onclose: () => void;
    // Thay bản làm việc hỏng của đúng một kho (phiếu P-G11): không hỏi tên và nơi đặt kho mới.
    replacing?: ReplaceTarget | null;
    onsearch?: () => Promise<void>;
    // Nơi vừa tìm không có bản sao lưu dùng được cho kho này.
    searchProblem?: string | null;
    // Các dòng về nơi sao lưu cũ, thiết lập và bản cũ ở bước «Đã phục hồi».
    receipt?: JobReceipt | null;
    // Phần viết sau bản đã chọn: đã lấy gì, chưa lấy được gì (phiếu P-G72).
    later?: LaterOutcome | null;
    ready?: boolean;
    destination?: string | null;
    onkeepdestination?: () => void;
    onchoosedestination?: () => Promise<void>;
    onshowreplaced?: () => Promise<unknown>;
  }

  let {
    open = $bindable(),
    generations,
    unreadable,
    restored,
    noVault = false,
    backupDisabled = false,
    parent,
    taken,
    onchoose,
    onrestore,
    onbackup,
    onrelink,
    onopen,
    onclose,
    replacing = null,
    onsearch,
    searchProblem = null,
    receipt = null,
    later = null,
    ready = true,
    destination = null,
    onkeepdestination,
    onchoosedestination,
    onshowreplaced,
  }: Props = $props();
  let choice = $state("");
  let reviewing = $state(false);
  let details = $state<HTMLElement>();
  // Tên tác giả tự gõ cho đúng thế hệ đang chọn; đổi thế hệ thì về tên gợi ý theo ngày giờ của bản đó.
  let typed = $state.raw<{ id: string; name: string } | null>(null);
  // Ô «Lấy cả phần viết sau bản này» tác giả đã đổi cho đúng thế hệ đang chọn.
  let asked = $state.raw<{ id: string; take: boolean } | null>(null);
  let choosing = $state(false);
  let selector = $state<HTMLElement>();
  const selected = $derived(
    generations.find((generation) => generation.id === choice) ??
      generations.find(({ directory }) => !unreadable.has(directory)) ??
      generations[0],
  );
  // Chọn bản cũ hơn là muốn quay về lúc đó, nên không tự lấy phần viết sau (phiếu P-G72, ca 6).
  const takeLater = $derived.by(() => {
    if (!selected) return false;
    // Bản mới nhất không đọc được thì tác giả buộc phải lùi, không phải muốn quay về lúc đó.
    const newest = Math.max(
      ...generations
        .filter(({ directory }) => !unreadable.has(directory))
        .map((entry) => entry.commit_seq),
    );
    // Không có gói mới hơn đọc được thì vẫn hỏi lõi ở bản mới nhất, để nêu Truyện chỉ còn gói hỏng.
    return asked !== null && asked.id === selected.id
      ? asked.take
      : selected.commit_seq === newest;
  });
  const name = $derived(
    typed !== null && typed.id === selected?.id
      ? typed.name
      : selected
        ? freeFolderName(
            t("settings.restore.folder_name_default", {
              stamp: folderStamp(selected.published_utc_ms),
            }),
            taken,
          )
        : "",
  );
  const nameValid = $derived(validFolderName(name));
  const cards = $derived(
    generations.map((generation) => {
      const description = t("settings.restore.point_with_journal", {
        point: generation.commit_seq,
        journal: journalState(generation),
      });
      return {
        id: generation.id,
        title: backupDate(generation.published_utc_ms),
        description: unreadable.has(generation.directory)
          ? t("settings.restore.point_unreadable", { description })
          : description,
      };
    }),
  );

  $effect(() => {
    if (!open) {
      reviewing = false;
      choice = "";
      typed = null;
      asked = null;
    } else if (selected && choice !== selected.id) {
      choice = selected.id;
    }
  });

  async function review() {
    reviewing = true;
    await tick();
    details?.focus();
  }

  async function choose() {
    if (choosing) return null;
    choosing = true;
    try {
      return await onchoose();
    } finally {
      choosing = false;
    }
  }

  let searchError = $state<unknown>(null);

  async function search() {
    if (choosing) return;
    choosing = true;
    searchError = null;
    try {
      await onsearch?.();
    } catch (received) {
      searchError = received;
    } finally {
      choosing = false;
    }
  }

  async function confirm(generation: BackupGeneration) {
    if (replacing !== null) {
      onrestore(generation, replacing.folder, takeLater);
      close();
      return;
    }
    const folder = name.trim();
    const place = parent ?? (await choose());
    // Hủy hộp chọn thì ở lại bước này; hộp đã đóng trong lúc chờ thì thôi.
    if (place === null || !open) return;
    // Đóng hộp làm mới các lựa chọn, nên đọc trước.
    const include = takeLater;
    close();
    onrestore(generation, joinFolder(place, folder), include);
  }

  async function back() {
    reviewing = false;
    await tick();
    selector
      ?.querySelector<HTMLElement>("input:checked, [role=combobox]")
      ?.focus();
  }

  function close() {
    open = false;
    onclose();
  }

  const title = $derived(
    t(
      generations.length === 0
        ? onrelink
          ? "settings.restore.unread"
          : "settings.restore.empty"
        : reviewing
          ? "settings.restore.review"
          : "settings.restore.title",
    ),
  );
</script>

<Dialog bind:open {title} size="medium" oncancel={onclose}>
  {#if !selected}
    <p>
      {t(
        onrelink
          ? "settings.restore.unread_description"
          : "settings.restore.empty_description",
      )}
    </p>
  {:else if reviewing}
    <dl class="details" bind:this={details} tabindex="-1">
      <dt>{t("settings.restore.generation")}</dt>
      <dd>{backupDate(selected.published_utc_ms)}</dd>
      <dt>{t("settings.restore.revision")}</dt>
      <dd>{selected.commit_seq}</dd>
      <dt>{t("settings.backup.scope")}</dt>
      <dd>{t("settings.backup.library")}</dd>
      <dt>{t("settings.restore.journal")}</dt>
      <dd>
        {journalState(selected)}
      </dd>
      {#if replacing !== null}
        <dt>{t("settings.restore.replace.vault")}</dt>
        <dd title={shownPath(replacing.folder)}>
          {middlePath(shownPath(replacing.folder))}
        </dd>
      {/if}
      <dt>{t("settings.restore.result")}</dt>
      <dd>
        {t(
          replacing === null
            ? "settings.restore.result_description"
            : "settings.restore.replace.result",
        )}
      </dd>
      {#if replacing === null}
        <dt>{t("settings.restore.place")}</dt>
        <dd class="place">
          <span title={parent === null ? undefined : shownPath(parent)}>
            {parent === null
              ? t("settings.restore.place_unset")
              : middlePath(shownPath(parent))}
          </span>
          <Button
            label={t("settings.restore.place_choose")}
            disabled={choosing}
            onclick={() => void choose()}
          />
        </dd>
      {/if}
    </dl>
    {#if selected.later}
      {@const { id } = selected}
      {@const date = backupDate(selected.published_utc_ms)}
      <div class="later" data-later>
        <p>
          {t("settings.restore.later.available", {
            date,
            parts: laterParts(
              selected.later.stories,
              selected.later.library_items,
            ),
            latest: backupDate(selected.later.latest_utc_ms),
          })}
        </p>
        <Checkbox
          label={t("settings.restore.later.include")}
          checked={takeLater}
          onchange={(take: boolean) => (asked = { id, take })}
        />
        {#if takeLater}
          <p>
            {t(
              // Thay kho hỏng thì nhật ký lấy từ bản cũ khi còn đọc được, không theo giờ này.
              selected.journal.status === "present" && replacing === null
                ? "settings.restore.later.library_with_journal"
                : "settings.restore.later.library",
              { date },
            )}
          </p>
        {/if}
      </div>
    {/if}
    {#if replacing !== null}
      <p data-replace-loss>
        {#if selected.later && takeLater}
          {t(
            replacing.lost
              ? "settings.restore.replace.loss_later_no_copy"
              : "settings.restore.replace.loss_later",
          )}
        {:else}
          {t(
            replacing.lost
              ? "settings.restore.replace.loss_no_copy"
              : "settings.restore.replace.loss",
            { date: backupDate(selected.published_utc_ms) },
          )}
        {/if}
      </p>
      {#if replacing.chapter !== null}
        <p>
          {t("settings.restore.replace.chapter", { title: replacing.chapter })}
        </p>
      {/if}
    {:else}
      <div class="name">
        <TextField
          label={t("settings.restore.folder_name")}
          value={name}
          error={nameValid
            ? undefined
            : t("settings.restore.folder_name_error")}
          required
          oninput={(value: string) =>
            (typed = { id: selected.id, name: value })}
        />
      </div>
      <p>
        {t(
          noVault
            ? "settings.restore.safety_no_vault"
            : "settings.restore.safety",
        )}
      </p>
    {/if}
  {:else}
    <p>{t("settings.restore.choose_description")}</p>
    <div bind:this={selector}>
      {#if generations.length >= 4}
        <Dropdown
          label={t("settings.restore.generation")}
          bind:value={choice}
          options={cards.map(({ id, title, description }) => ({
            value: id,
            label: t("settings.restore.option", { title, description }),
          }))}
        />
      {:else}
        <SelectionCards
          label={t("settings.restore.generation")}
          {cards}
          bind:value={choice}
        />
      {/if}
    </div>
    {#if replacing !== null && onsearch}
      <div class="search">
        <Button
          label={t("settings.restore.replace.search")}
          busy={choosing}
          onclick={() => void search()}
        />
        {#if searchProblem !== null}<p role="alert">{searchProblem}</p>{/if}
        {#if searchError !== null}<ErrorState error={searchError} />{/if}
      </div>
    {/if}
  {/if}
  {#snippet footer()}
    {#if !selected}
      <Button label={t("settings.common.close")} onclick={close} />
      {#if onrelink}
        <Button
          variant="primary"
          label={t("settings.recovery.relink")}
          onclick={() => {
            close();
            onrelink();
          }}
        />
      {:else}
        <Button
          variant="primary"
          label={t("settings.restore.backup_library")}
          disabled={backupDisabled}
          onclick={() => {
            close();
            onbackup?.();
          }}
        />
      {/if}
    {:else if reviewing}
      {@const generation = selected}
      <Button label={t("settings.common.back")} onclick={() => void back()} />
      <Button
        variant="primary"
        label={t("settings.restore.confirm")}
        disabled={!nameValid || choosing}
        onclick={() => void confirm(generation)}
      />
    {:else}
      <Button label={t("settings.common.cancel")} onclick={close} />
      <Button
        variant="primary"
        label={t("settings.common.next")}
        onclick={() => void review()}
      />
    {/if}
  {/snippet}
</Dialog>

{#if restored !== null}
  {@const folder = restored.folder}
  {@const journal = journalResult(restored.journal)}
  <Dialog
    primaryOnOpen
    open
    title={t("settings.restore.complete")}
    size="medium"
    oncancel={onclose}
  >
    <p>
      {t(
        receipt?.replaced
          ? receipt.old_copy_kept
            ? "settings.restore.replace.complete"
            : "settings.restore.replace.complete_no_copy"
          : noVault
            ? "settings.restore.complete_no_vault"
            : "settings.restore.complete_description",
      )}
    </p>
    <dl class="details">
      <dt>
        {t(
          receipt?.replaced
            ? "settings.restore.replace.vault"
            : "settings.restore.new_folder",
        )}
      </dt>
      <dd title={shownPath(folder)}>{middlePath(shownPath(folder))}</dd>
      {#if journal !== null}
        <dt>{t("settings.restore.journal")}</dt>
        <dd>{journal}</dd>
      {/if}
      <dt>{t("settings.restore.index")}</dt>
      <dd>{t("settings.restore.index_running")}</dd>
    </dl>
    {#if later !== null}
      <RestoredLater {later} replaced={receipt?.replaced === true} />
    {/if}
    {#if receipt !== null}
      <RestoredDetails
        {receipt}
        {ready}
        {destination}
        onkeep={() => onkeepdestination?.()}
        onchoose={async () => onchoosedestination?.()}
        onshow={async () => onshowreplaced?.()}
      />
    {/if}
    {#snippet footer()}
      <Button label={t("settings.common.close")} onclick={onclose} />
      {#if !receipt?.replaced}
        <Button
          variant="primary"
          label={t("settings.restore.open")}
          onclick={() => {
            // Chụp chuỗi trước khi onclose() đặt restored = null vì @const trong Svelte 5 là derived.
            const target = folder;
            onclose();
            onopen(target);
          }}
        />
      {/if}
    {/snippet}
  </Dialog>
{/if}

<style>
  p {
    margin: 0 0 var(--space-3);
  }
  .details {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
    gap: var(--space-2) calc(var(--space-3) + var(--space-1) / 2);
    margin: 0 0 var(--space-3);
  }
  .details:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--space-1);
  }
  .search {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    margin-block-start: var(--space-3);
  }
  .place {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .later {
    margin: 0 0 var(--space-3);
  }
  .later p {
    margin: 0;
  }
  .name {
    margin: 0 0 var(--space-3);
  }
  dt {
    color: var(--color-text-muted);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
