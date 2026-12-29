<!-- Chọn cách nhận bộ của Thư viện (phiếu P-B78, A22 mục 3). Có mục riêng cần nối, giữ hay bỏ thì qua
     bước xem trước. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SelectionCards from "../../ui/basic/SelectionCards.svelte";
  import { listName, useCount } from "./labels";
  import type { ApplyMode, ApplyPreview } from "./lists";
  import type { SetDialogHandle } from "./set-dialog";
  import SetDialog from "./SetDialog.svelte";

  interface Props {
    crumb: string;
    // Cách Truyện đang nhận bộ.
    current: "reference" | "own";
    // Rỗng thì áp ngay, không qua xem trước.
    preview: ApplyPreview | null;
    // Mở từ «Chuyển thành bản riêng…»: cách áp đã chọn, vào thẳng bước xem trước.
    converting?: boolean;
    onclosed: (mode: ApplyMode | null) => void;
  }

  let {
    crumb,
    current,
    preview,
    converting = false,
    onclosed,
  }: Props = $props();

  let mode = $state<string>(
    untrack(() => (converting || current === "own" ? "copy" : "reference")),
  );
  let previewing = $state(untrack(() => converting));
  let result: ApplyMode | null = null;
  let box: SetDialogHandle;

  const cards = [
    {
      id: "copy",
      title: t("settings_writing.apply.copy"),
      description: t("settings_writing.apply.copy_text"),
    },
    {
      id: "reference",
      title: t("settings_writing.apply.reference"),
      description: t("settings_writing.apply.reference_text"),
    },
  ];
  const groups = $derived(
    preview
      ? [
          {
            title: t("settings_writing.apply.linked"),
            rows: preview.linked.map(({ list, name }) =>
              [name, listName(list)].join(" · "),
            ),
          },
          {
            title: t(
              mode === "copy"
                ? "settings_writing.apply.kept_copy"
                : "settings_writing.apply.kept_reference",
            ),
            rows: preview.kept.map(({ list, name, count }) =>
              [name, listName(list), useCount(list, count)].join(" · "),
            ),
          },
          {
            title: t("settings_writing.apply.dropped"),
            rows: preview.dropped.map(({ list, name }) =>
              [name, listName(list)].join(" · "),
            ),
          },
        ]
      : [],
  );

  function confirm(): void {
    result = mode === "copy" ? "copy" : "reference";
    box.close();
  }
</script>

<SetDialog
  bind:this={box}
  title={previewing
    ? t("settings_writing.edit.title_preview")
    : t("settings_writing.apply.title")}
  {crumb}
  step={previewing ? "preview" : "choose"}
  onclosed={() => onclosed(result)}
>
  {#if previewing}
    <div class="preview" tabindex="-1" role="group" data-focus>
      {#each groups as group (group.title)}
        <section>
          <h3>{group.title}</h3>
          {#if group.rows.length}
            <ul>
              {#each group.rows as row (row)}<li>{row}</li>{/each}
            </ul>
          {:else}
            <p>{t("settings_writing.apply.none")}</p>
          {/if}
        </section>
      {/each}
      <p>{t("settings_writing.apply.note")}</p>
    </div>
  {:else}
    <div data-focus>
      <SelectionCards
        label={t("settings_writing.apply.label")}
        {cards}
        bind:value={mode}
      />
    </div>
  {/if}
  {#snippet footer()}
    <Button
      label={t("settings_writing.apply.cancel")}
      onclick={() => {
        if (previewing && !converting) previewing = false;
        else box.close();
      }}
    />
    {#if preview && !previewing}
      <Button
        label={t("settings_writing.apply.next")}
        variant="primary"
        onclick={() => (previewing = true)}
      />
    {:else}
      <!-- Đang Tham chiếu, không có mục trùng tên để nối mà chọn lại Tham chiếu thì không có gì để áp. -->
      <Button
        label={t("settings_writing.apply.confirm")}
        variant="primary"
        disabled={!preview && mode === "reference"}
        onclick={(event: MouseEvent) => {
          // Nút này hiện đúng chỗ nút «Tiếp»: lần bấm thứ hai của cú bấm đúp chưa phải là đồng ý.
          if (event.detail <= 1) confirm();
        }}
      />
    {/if}
  {/snippet}
</SetDialog>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    outline: 0;
    overflow-wrap: anywhere;
  }

  h3 {
    margin: 0;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
  }

  ul {
    margin: 0;
    padding-inline-start: var(--space-4);
  }

  p,
  li {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
