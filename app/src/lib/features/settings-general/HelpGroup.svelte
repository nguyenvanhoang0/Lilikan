<!-- Nhóm Trợ giúp (A22 `s_s_help`). Toàn văn đi cùng bản dựng nên đọc được khi mất mạng và khi kho khóa. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import fontLicense from "../../ui/token/fonts/OFL.txt?raw";
  import SettingRow from "./SettingRow.svelte";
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

  let notices = $state<string | null>(null);
  let failed = $state(false);
  let generation = 0;
  async function load() {
    const id = ++generation;
    failed = false;
    notices = null;
    try {
      const response = await globalThis.fetch("/THIRD-PARTY-NOTICES.txt");
      if (!response.ok) throw new Error("Cannot load notices");
      const body = await response.text();
      if (id === generation) notices = body;
    } catch {
      if (id === generation) failed = true;
    }
  }
  function read(next: Reading) {
    if (live && next === "software_license") void load();
    reading = next;
    open = true;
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
  <!-- Vùng cuộn nhận focus để đọc bằng bàn phím. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class="reading"
    role="region"
    aria-label={text(`${reading}.title`)}
    tabindex="0"
  >
    {#if reading === "software_license"}
      {#if live}
        {#if failed}<p>{text("failed")}</p>
          <Button label={text("retry")} onclick={() => void load()} />
        {:else if notices !== null}<div class="notices">{notices}</div>{/if}
      {:else}<ul>
          {#each licenses as { name, license } (name)}
            <li><strong>{name}</strong> · {license}</li>
          {/each}
        </ul>{/if}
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
  .notices {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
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

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
