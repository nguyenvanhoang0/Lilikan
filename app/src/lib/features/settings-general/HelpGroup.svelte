<!-- Nhóm Trợ giúp (A22 `s_s_help`). Toàn văn đi cùng bản dựng nên đọc được khi mất mạng và khi kho khóa. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SelectableList from "../../ui/basic/SelectableList.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import fontLicense from "../../ui/token/fonts/OFL.txt?raw";
  import SettingRow from "./SettingRow.svelte";
  import { loadLicenses } from "./licenses";
  import type { SoftwareLicense } from "./settings";

  interface Props {
    live?: boolean;
    licenses: readonly SoftwareLicense[];
    onshortcuts: () => void;
  }

  let { live = false, licenses, onshortcuts }: Props = $props();

  type Reading = "guide" | "font_license" | "software_license";

  let reading = $state<Reading>("guide");
  let open = $state(false);

  const text = (key: string) => t(`settings_general.help.${key}`);

  let region = $state<HTMLElement>();
  let bundled = $state.raw<readonly SoftwareLicense[] | null>(null);
  let failed = $state(false);
  // Mục đang chọn giữ nguyên khi đọc toàn văn, để quay lại đúng chỗ trong danh sách.
  let selected = $state<string | null>(null);
  let detail = $state.raw<SoftwareLicense | null>(null);
  const shown = $derived(live ? bundled : licenses);
  const items = $derived(
    (shown ?? []).map((item, index) => ({
      // Một tên có thể có hai phiên bản, hoặc ở cả kho Rust và JS: lấy vị trí làm mã.
      id: String(index),
      label: `${item.name} · ${item.license}`,
      meta: item.version,
    })),
  );
  let generation = 0;
  async function load() {
    const id = ++generation;
    failed = false;
    bundled = null;
    try {
      const list = await loadLicenses();
      if (id === generation) bundled = list;
    } catch {
      if (id === generation) failed = true;
    }
  }
  function read(next: Reading) {
    if (live && next === "software_license") void load();
    selected = null;
    detail = null;
    reading = next;
    open = true;
  }
  async function openText(id: string) {
    detail = shown?.[Number(id)] ?? null;
    await tick();
    // Vào thẳng vùng chữ để cuộn bằng phím; nút quay lại đứng ngay trước nó.
    region?.scrollTo(0, 0);
    region?.focus();
  }
  async function backToList() {
    detail = null;
    await tick();
    region?.querySelector<HTMLElement>('[aria-selected="true"]')?.focus();
  }
</script>

{#snippet row(id: string, onclick: () => void)}
  <SettingRow {id} label={text(id)} description={text(`${id}.description`)}>
    <Button label={text(`${id}.open`)} {onclick} />
  </SettingRow>
{/snippet}

<section class="block">
  <h3>{text("block.guide")}</h3>
  {@render row("guide", () => read("guide"))}
  {@render row("shortcuts", onshortcuts)}
</section>
<section class="block">
  <h3>{text("block.license")}</h3>
  {@render row("font_license", () => read("font_license"))}
  {@render row("software_license", () => read("software_license"))}
</section>

<Dialog bind:open size="preview" title={text(`${reading}.title`)}>
  <p class="crumb">{text(`${reading}.crumb`)}</p>
  {#if detail}
    <div class="back">
      <Button
        label={text("software_license.back")}
        onclick={() => void backToList()}
      />
    </div>
  {/if}
  <!-- Vùng cuộn nhận focus để đọc bằng bàn phím; danh sách thì từng mục đã nhận focus. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    bind:this={region}
    class="reading"
    role="region"
    aria-label={detail?.name ?? text(`${reading}.title`)}
    tabindex={reading === "software_license" && !detail ? undefined : 0}
  >
    {#if detail}
      <p class="name">{detail.name} {detail.version} · {detail.license}</p>
      {#if detail.source}
        <p>
          {t("settings_general.help.software_license.source", {
            url: detail.source,
          })}
        </p>
      {/if}
      {#if detail.synthesized}<p>{text("software_license.synthesized")}</p>{/if}
      {#each detail.texts as body, index (index)}
        <div class="license">{body}</div>
      {/each}
    {:else if reading === "software_license"}
      {#if live && failed}<p>{text("failed")}</p>
        <Button label={text("retry")} onclick={() => void load()} />
      {:else if shown}
        <SelectableList
          label={text("software_license.title")}
          {items}
          bind:selected
          onactivate={(id: string) => void openText(id)}
        />
      {/if}
    {:else}
      {reading === "guide" ? text("guide.body") : fontLicense}
    {/if}
  </div>
  {#snippet footer()}
    <Button
      label={t("settings_general.close")}
      onclick={() => (open = false)}
    />
  {/snippet}
</Dialog>

<style>
  .back {
    margin-block-end: var(--space-2);
  }
  .name {
    margin-block-start: 0;
    font-weight: var(--font-weight-strong);
  }
  .license {
    padding-block: var(--space-3);
    border-top: var(--border-width) solid var(--color-line);
    white-space: pre-wrap;
  }
  .crumb {
    margin: 0 0 var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .reading {
    max-block-size: calc(var(--space-8) * 4);
    overflow: auto;
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
    line-height: 1.6;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }

  .reading:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
