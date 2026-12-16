<script lang="ts">
  import { t } from "../../i18n/translate";
  import Picker from "../overlay/Picker.svelte";
  import { usesPicker } from "../overlay/choice";

  const key = "ui.overlay.catalog.picker";
  const groups = [
    {
      title: t(`${key}.characters`),
      options: [
        {
          value: "doan",
          label: t(`${key}.doan`),
          count: t(`${key}.uses`, { count: 2 }),
        },
        {
          value: "ong-sau",
          label: t(`${key}.ong_sau`),
          description: t(`${key}.description`),
          count: t(`${key}.uses`, { count: 12 }),
          swatch: "--color-accent",
        },
        {
          value: "an",
          label: t(`${key}.an`),
          count: t(`${key}.uses`, { count: 2 }),
        },
      ],
    },
    {
      title: t(`${key}.places`),
      options: [
        {
          value: "ben-go",
          label: t(`${key}.ben_go`),
          count: t(`${key}.uses`, { count: 8 }),
          swatch: "--color-warm",
        },
        {
          value: "chuong",
          label: t(`${key}.chuong`),
          count: t(`${key}.uses`, { count: 0 }),
        },
      ],
    },
  ] as const;

  const emptyGroups = [
    { title: groups[0].title, options: [groups[0].options[1]] },
  ];
  const longGroups = [
    {
      title: t(`${key}.chapters`),
      options: Array.from({ length: 40 }, (_, index) => ({
        value: String(index + 1),
        label: t(
          index === 0
            ? `${key}.long_chapter`
            : "ui.overlay.catalog.dropdown.chapter_option",
          { number: index + 1 },
        ),
        count: t(`${key}.uses`, { count: 40 - index }),
      })),
    },
  ];

  const optionCount = groups.reduce(
    (count, group) => count + group.options.length,
    0,
  );
  const unit = t(`${key}.unit`);
  let single = $state("");
  let multiple = $state<string[]>([]);
  let empty = $state("");
  let long = $state("1");
</script>

<div class="examples">
  <section data-picker-example="single">
    <h3>{t(`${key}.single`)}</h3>
    {#if usesPicker({ optionCount, multiple: false, grouped: true })}
      <Picker
        label={t(`${key}.single_label`)}
        {unit}
        {groups}
        bind:value={single}
      />
    {/if}
  </section>
  <section data-picker-example="multiple">
    <h3>{t(`${key}.multiple`)}</h3>
    <Picker
      label={t(`${key}.multiple_label`)}
      {unit}
      {groups}
      multiple
      bind:value={multiple}
    />
  </section>
  <section data-picker-example="empty">
    <h3>{t(`${key}.empty`)}</h3>
    <Picker
      label={t(`${key}.empty_label`)}
      {unit}
      groups={emptyGroups}
      bind:value={empty}
    />
  </section>
  <section data-picker-example="scroll">
    <h3>{t(`${key}.scroll`)}</h3>
    <Picker
      label={t(`${key}.chapters`)}
      unit={t(`${key}.chapter_unit`)}
      groups={longGroups}
      bind:value={long}
    />
  </section>
</div>

<style>
  .examples {
    display: grid;
    grid-template-columns: repeat(
      auto-fit,
      minmax(min(100%, calc(4 * var(--space-8))), 1fr)
    );
    gap: var(--space-4);
  }

  section {
    min-width: 0;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
  }

  h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--font-size-secondary);
  }
</style>
