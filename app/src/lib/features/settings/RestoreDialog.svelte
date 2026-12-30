<script lang="ts">
  import { tick } from "svelte";
  import type { BackupGeneration } from "../../bridge/backup-commands";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SelectionCards from "../../ui/basic/SelectionCards.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { backupDate, middlePath } from "./backup-text";

  interface Props {
    open: boolean;
    generations: readonly BackupGeneration[];
    restored: string | null;
    // Mở từ màn Chưa mở kho (phiếu P-E71): chữ không nhắc tới kho đang mở, và không có lối sao lưu.
    noVault?: boolean;
    backupDisabled?: boolean;
    onrestore: (generation: BackupGeneration) => void;
    onbackup?: () => void;
    onopen: (folder: string) => void;
    onclose: () => void;
  }

  let {
    open = $bindable(),
    generations,
    restored,
    noVault = false,
    backupDisabled = false,
    onrestore,
    onbackup,
    onopen,
    onclose,
  }: Props = $props();
  let choice = $state("");
  let reviewing = $state(false);
  let details = $state<HTMLElement>();
  let selector = $state<HTMLElement>();
  const selected = $derived(
    generations.find((generation) => generation.id === choice) ??
      generations[0],
  );
  const cards = $derived(
    generations.map((generation) => ({
      id: generation.id,
      title: backupDate(generation.published_utc_ms),
      description: t(
        generation.journal_included
          ? "settings.restore.point_with_journal"
          : "settings.restore.point",
        { point: generation.commit_seq },
      ),
    })),
  );

  $effect(() => {
    if (!open) {
      reviewing = false;
      choice = "";
    } else if (selected && choice !== selected.id) {
      choice = selected.id;
    }
  });

  async function review() {
    reviewing = true;
    await tick();
    details?.focus();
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
        ? "settings.restore.empty"
        : reviewing
          ? "settings.restore.review"
          : "settings.restore.title",
    ),
  );
</script>

<Dialog bind:open {title} size="medium" oncancel={onclose}>
  {#if !selected}
    <p>{t("settings.restore.empty_description")}</p>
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
        {t(
          selected.journal_included
            ? "settings.restore.included"
            : "settings.restore.excluded",
        )}
      </dd>
      <dt>{t("settings.restore.result")}</dt>
      <dd>{t("settings.restore.result_description")}</dd>
    </dl>
    <p>
      {t(
        noVault
          ? "settings.restore.safety_no_vault"
          : "settings.restore.safety",
      )}
    </p>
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
  {/if}
  {#snippet footer()}
    {#if !selected}
      <Button label={t("settings.common.close")} onclick={close} />
      <Button
        variant="primary"
        label={t("settings.restore.backup_library")}
        disabled={backupDisabled}
        onclick={() => {
          close();
          onbackup?.();
        }}
      />
    {:else if reviewing}
      {@const generation = selected}
      <Button label={t("settings.common.back")} onclick={() => void back()} />
      <Button
        variant="primary"
        label={t("settings.restore.confirm")}
        onclick={() => {
          close();
          onrestore(generation);
        }}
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
  {@const folder = restored}
  <Dialog
    open
    title={t("settings.restore.complete")}
    size="medium"
    oncancel={onclose}
  >
    <p>
      {t(
        noVault
          ? "settings.restore.complete_no_vault"
          : "settings.restore.complete_description",
      )}
    </p>
    <dl class="details">
      <dt>{t("settings.restore.new_folder")}</dt>
      <dd title={folder}>{middlePath(folder)}</dd>
      <dt>{t("settings.restore.index")}</dt>
      <dd>{t("settings.restore.index_running")}</dd>
    </dl>
    {#snippet footer()}
      <Button label={t("settings.common.close")} onclick={onclose} />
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
  dt {
    color: var(--color-text-muted);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
