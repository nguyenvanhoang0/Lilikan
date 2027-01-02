<!-- Nhóm Trợ giúp (A22 `s_s_help`). Toàn văn đi cùng bản dựng nên đọc được khi mất mạng, khi kho khóa và khi kho chưa
     mở được (phiếu P-F70). -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import type { CfgDiagReportGetRes } from "../../types/gen/CfgDiagReportGetRes";
  import Button from "../../ui/basic/Button.svelte";
  import SelectableList from "../../ui/basic/SelectableList.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import fontLicense from "../../ui/token/fonts/OFL.txt?raw";
  import {
    emptyReport,
    failureReport,
    isEmptyReport,
    unreadReport,
  } from "./failure-report";
  import SearchBox from "./SearchBox.svelte";
  import SettingRow from "./SettingRow.svelte";
  import { loadLicenses } from "./licenses";
  import {
    HELP_TOPICS,
    type HelpPage,
    type HelpTopic,
    type SoftwareLicense,
  } from "./settings";
  import {
    COPY_RESULT_KEYS,
    type AppVersion,
    type CopyResult,
  } from "./version";
  import VersionLine from "./VersionLine.svelte";

  interface Props {
    live?: boolean;
    licenses: readonly SoftwareLicense[];
    // Mở một trang mà mục hướng dẫn nói tới.
    onopen: (page: HelpPage) => void;
    // Kho chưa mở: trang cần kho thì mờ, chỉ «Thư viện chức năng» còn mở được.
    closed?: boolean;
    readVersion?: () => Promise<AppVersion>;
    // Các lần lỗi, sập, treo máy này đã ghi (phiếu P-F88, ca 20; P-U02); không cần kho.
    readFailures?: () => Promise<CfgDiagReportGetRes>;
  }

  let {
    live = false,
    licenses,
    onopen,
    closed = false,
    readVersion,
    readFailures,
  }: Props = $props();

  type Reading = "guide" | "font_license" | "software_license";

  let reading = $state<Reading>("guide");
  let open = $state(false);

  const text = (key: string) => t(`settings_general.help.${key}`);

  let region = $state<HTMLElement>();
  let versionLine = $state<{
    copy(
      compose?: (version: string) => Promise<string>,
    ): Promise<CopyResult | null>;
  }>();
  // Nút «Sao chép báo lỗi» có thể đứng xa dòng phiên bản ở đầu trang nên hiện kết quả ngay dưới nút.
  let reported = $state<string | null>(null);
  let bundled = $state.raw<readonly SoftwareLicense[] | null>(null);
  let failed = $state(false);
  // Mục đang chọn giữ nguyên khi đọc toàn văn, để quay lại đúng chỗ trong danh sách.
  let selected = $state<string | null>(null);
  let detail = $state.raw<SoftwareLicense | null>(null);
  const shown = $derived(live ? bundled : licenses);
  let filter = $state("");
  const items = $derived.by(() => {
    const needle = foldVi(filter.trim());
    return (shown ?? []).flatMap((item, index) =>
      foldVi(item.name).includes(needle)
        ? [
            {
              // Một tên có thể có hai phiên bản, hoặc ở cả kho Rust và JS: lấy vị trí làm mã.
              id: String(index),
              label: `${item.name} · ${item.license}`,
              meta: item.version,
            },
          ]
        : [],
    );
  });
  let generation = 0;
  async function load(): Promise<boolean> {
    const id = ++generation;
    failed = false;
    bundled = null;
    try {
      const list = await loadLicenses();
      if (id === generation) bundled = list;
    } catch {
      if (id === generation) failed = true;
    }
    return id === generation;
  }
  // Nút «Thử lại» biến mất khi đọc lại: focus sang danh sách, hoặc về nút mới nếu lại lỗi.
  async function retry() {
    const current = await load();
    await tick();
    if (!current || !open || detail) return;
    region?.querySelector<HTMLElement>('[tabindex="0"], button')?.focus();
  }
  async function reportProblem() {
    reported = null;
    let said = text("report_problem.copied");
    const result = await versionLine?.copy(async (version) => {
      try {
        const report = (await readFailures?.()) ?? { failures: [], runs: [] };
        if (isEmptyReport(report))
          said = t("settings_general.help.report_problem.none", {
            none: emptyReport(),
          });
        return failureReport(version, report);
      } catch {
        said = text("report_problem.unread");
        return unreadReport(version);
      }
    });
    if (!result) return;
    reported = result === "done" ? said : t(COPY_RESULT_KEYS[result]);
  }
  function read(next: Reading) {
    if (live && next === "software_license") void load();
    selected = null;
    detail = null;
    filter = "";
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

{#snippet row(
  id: string,
  onclick: () => void,
  needsVault = false,
  prose = false,
  result: string | null | undefined = undefined,
)}
  <SettingRow
    {id}
    label={text(id)}
    description={text(`${id}.description`)}
    {prose}
  >
    <div class="action">
      <Button
        label={text(`${id}.open`)}
        disabled={needsVault && closed}
        {onclick}
      />
      {#if needsVault && closed}<small>{text("needs_vault")}</small>{/if}
      {#if result !== undefined}
        <small role="status">{result ?? ""}</small>
      {/if}
    </div>
  </SettingRow>
{/snippet}

{#snippet topic({ id, page }: HelpTopic)}
  {#if page === "version"}
    {#if readVersion}
      {@render row(id, () => void reportProblem(), false, true, reported)}
    {/if}
  {:else}
    {@render row(id, () => onopen(page), page !== "features", true)}
  {/if}
{/snippet}

{#if readVersion}
  <section class="block">
    <h3>{text("block.version")}</h3>
    <VersionLine bind:this={versionLine} read={readVersion} />
  </section>
{/if}
<section class="block">
  <h3>{text("block.guide")}</h3>
  {@render row("guide", () => read("guide"))}
  {@render row("feature_library", () => onopen("features"))}
  {@render row("shortcuts", () => onopen("keys"), true)}
</section>
<section class="block">
  <h3>{text("block.topics")}</h3>
  {#each HELP_TOPICS as item (item.id)}{@render topic(item)}{/each}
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
  {#if reading === "software_license" && !detail && shown}
    <div class="filter">
      <SearchBox
        label={text("software_license.filter")}
        placeholder={text("software_license.filter")}
        bind:value={filter}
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
      {#if detail.terms}
        <p>
          {t("settings_general.help.software_license.terms", {
            url: detail.terms,
          })}
        </p>
      {/if}
      {#if detail.synthesized}<p>{text("software_license.synthesized")}</p>{/if}
      {#each detail.texts as body, index (index)}
        <div class="license">{body}</div>
      {/each}
    {:else if reading === "software_license"}
      {#if live && failed}<p>{text("failed")}</p>
        <Button label={text("retry")} onclick={() => void retry()} />
      {:else if shown && items.length === 0}
        <p role="status">{text("software_license.no_match")}</p>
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
  .action {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: var(--space-1);
  }
  small {
    max-inline-size: 28ch;
    text-align: end;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
  .back,
  .filter {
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
