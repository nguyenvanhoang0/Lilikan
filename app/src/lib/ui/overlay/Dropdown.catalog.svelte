<!-- Ví dụ catalog của dropdown chọn một (P6): đúng và sai theo quy tắc 01/12, ô lọc, dòng mô tả. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Dropdown from "./Dropdown.svelte";
  import { usesDropdown, type ChoiceOption } from "./choice";

  const sortOptions: ChoiceOption[] = [
    "manual",
    "title",
    "edited",
    "created",
    "words",
  ].map((key) => ({
    value: key,
    label: t(`ui.overlay.catalog.dropdown.sort_${key}`),
  }));

  const chapterOptions: ChoiceOption[] = Array.from(
    { length: 12 },
    (_, index) => ({
      value: String(index + 1),
      label: t("ui.overlay.catalog.dropdown.chapter_option", {
        number: index + 1,
      }),
    }),
  );

  // "Đào" và "Dũng" để thử nhảy chữ đầu không phân biệt dấu: nhấn `d` tới Đ và D (P-B09).
  const characters = ["hanh", "loi", "tu", "dao", "dung"].map((key) =>
    t(`ui.overlay.catalog.character.${key}`),
  );
  const povOptions: ChoiceOption[] = [
    {
      value: "narrator",
      label: t("ui.overlay.catalog.dropdown.pov_narrator"),
      description: t("ui.overlay.catalog.dropdown.pov_narrator_description"),
    },
    ...characters.map((name, index) => ({
      value: `character-${index}`,
      label: name,
      description: t("ui.overlay.catalog.dropdown.pov_character", { name }),
    })),
  ];

  let sort = $state("manual");
  let chapter = $state("12");
  let pov = $state("narrator");

  const sortLabel = $derived(
    sortOptions.find((option) => option.value === sort)?.label ?? "",
  );
</script>

<div class="examples">
  <section class="right" data-example="right">
    <h3>{t("ui.overlay.catalog.dropdown.right")}</h3>
    {#if usesDropdown(sortOptions.length)}
      <Dropdown
        label={t("ui.overlay.catalog.dropdown.sort")}
        options={sortOptions}
        bind:value={sort}
      />
    {/if}
    <p class="note" data-testid="sort-value">
      {t("ui.overlay.catalog.dropdown.selected", { value: sortLabel })}
    </p>
  </section>

  <section class="wrong" data-example="wrong">
    <h3>{t("ui.overlay.catalog.dropdown.wrong")}</h3>
    <!-- Hình minh họa mẫu sai, không bấm được. -->
    <div class="segments" aria-hidden="true">
      {#each sortOptions as option (option.value)}
        <span class:on={option.value === "manual"}>{option.label}</span>
      {/each}
    </div>
    <p class="note">{t("ui.overlay.catalog.dropdown.wrong_note")}</p>
  </section>

  <section data-example="filter">
    <h3>{t("ui.overlay.catalog.dropdown.with_filter")}</h3>
    <Dropdown
      label={t("ui.overlay.catalog.dropdown.chapter")}
      options={chapterOptions}
      bind:value={chapter}
    />
  </section>

  <section data-example="description">
    <h3>{t("ui.overlay.catalog.dropdown.with_description")}</h3>
    <Dropdown
      label={t("ui.overlay.catalog.dropdown.pov")}
      options={povOptions}
      bind:value={pov}
    />
  </section>
</div>

<style>
  .examples {
    display: grid;
    grid-template-columns: repeat(
      auto-fit,
      minmax(calc(4 * var(--space-8)), 1fr)
    );
    gap: var(--space-5);
  }

  section {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
  }

  .right {
    border-color: var(--color-accent);
  }

  .wrong {
    border-color: var(--color-error);
  }

  h3 {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    font-weight: var(--font-weight-strong);
  }

  .wrong h3 {
    color: var(--color-error);
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .segments {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .segments span {
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    font-size: var(--font-size-secondary);
    text-decoration: line-through;
    text-decoration-color: var(--color-error);
  }

  .segments .on {
    border-color: var(--color-accent);
  }
</style>
