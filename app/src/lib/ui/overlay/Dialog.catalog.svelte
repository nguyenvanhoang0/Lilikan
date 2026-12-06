<!-- Ví dụ catalog của dialog: hộp xác nhận (420 px) và cửa sổ vừa (480 px) có dropdown bên trong. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Dialog from "./Dialog.svelte";
  import Dropdown from "./Dropdown.svelte";
  import type { ChoiceOption } from "./choice";

  let confirmOpen = $state(false);
  let mediumOpen = $state(false);
  let lastAction = $state("");
  let name = $state(t("ui.overlay.catalog.row.bridge"));
  let sort = $state("manual");

  const sortOptions: ChoiceOption[] = [
    "manual",
    "title",
    "edited",
    "created",
  ].map((key) => ({
    value: key,
    label: t(`ui.overlay.catalog.dropdown.sort_${key}`),
  }));

  const cancelled = () =>
    (lastAction = t("ui.overlay.catalog.dialog.cancelled"));
</script>

<div class="examples">
  <button type="button" onclick={() => (confirmOpen = true)}>
    {t("ui.overlay.catalog.dialog.open_confirm")}
  </button>
  <button type="button" onclick={() => (mediumOpen = true)}>
    {t("ui.overlay.catalog.dialog.open_medium")}
  </button>
  <p class="note" data-testid="dialog-action">
    {t("ui.overlay.catalog.dialog.last_action", { action: lastAction })}
  </p>
</div>

<Dialog
  bind:open={confirmOpen}
  title={t("ui.overlay.catalog.dialog.confirm_title")}
  oncancel={cancelled}
>
  <p>{t("ui.overlay.catalog.dialog.confirm_body")}</p>
  {#snippet footer()}
    <!-- Hủy đứng trước để focus đầu tiên không rơi vào nút nguy hiểm (A11 §3). -->
    <button
      type="button"
      onclick={() => {
        confirmOpen = false;
        cancelled();
      }}
    >
      {t("ui.overlay.catalog.dialog.cancel")}
    </button>
    <button
      type="button"
      class="danger"
      onclick={() => {
        confirmOpen = false;
        lastAction = t("ui.overlay.catalog.dialog.confirmed");
      }}
    >
      {t("ui.overlay.catalog.dialog.confirm")}
    </button>
  {/snippet}
</Dialog>

<Dialog
  bind:open={mediumOpen}
  size="medium"
  title={t("ui.overlay.catalog.dialog.medium_title")}
  oncancel={cancelled}
>
  <label class="field">
    <span>{t("ui.overlay.catalog.dialog.name_label")}</span>
    <input type="text" bind:value={name} />
  </label>
  <Dropdown
    label={t("ui.overlay.catalog.dropdown.sort")}
    options={sortOptions}
    bind:value={sort}
  />
  {#snippet footer()}
    <button
      type="button"
      onclick={() => {
        mediumOpen = false;
        cancelled();
      }}
    >
      {t("ui.overlay.catalog.dialog.cancel")}
    </button>
    <button
      type="button"
      class="primary"
      onclick={() => {
        mediumOpen = false;
        lastAction = t("ui.overlay.catalog.dialog.saved", { name });
      }}
    >
      {t("ui.overlay.catalog.dialog.save")}
    </button>
  {/snippet}
</Dialog>

<style>
  .examples {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  /* Nút tạm của ví dụ; nút chung là việc của P-B06. */
  button {
    height: var(--control-height);
    padding: 0 var(--space-3);
    background: var(--color-paper);
    color: var(--color-text);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  button:focus-visible,
  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .primary {
    background: var(--color-accent);
    color: var(--color-on-accent);
    border-color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }

  .danger {
    background: var(--color-error-bg);
    color: var(--color-error);
    font-weight: var(--font-weight-strong);
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  p {
    margin: 0 0 var(--space-3);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin-bottom: var(--space-4);
    font-size: var(--font-size-label);
    color: var(--color-text-muted);
  }

  input {
    height: var(--control-height);
    padding: 0 var(--space-2);
    background: var(--color-bg);
    color: var(--color-text);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    font: inherit;
    font-size: var(--font-size-body);
  }
</style>
