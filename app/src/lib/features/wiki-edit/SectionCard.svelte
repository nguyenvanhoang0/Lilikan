<!-- Một mục của hồ sơ (A23 §3 `.sc`): tiêu đề, ⋯, rồi bài viết hoặc các trường theo cách soạn.
     Mục chưa có gì thu thành một dòng có «+ thêm» (A15 §3 «Mục trống»). -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import type { DocContent } from "../../editor/create-editor";
  import { t } from "../../i18n/translate";
  import TextField from "../../ui/basic/TextField.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import BodyEditor from "./BodyEditor.svelte";
  import type {
    SectionItem,
    TextItem,
    WikiAttribute,
    WikiProfile,
    WikiSectionEntry,
  } from "./profile";
  import QuoteLine from "./QuoteLine.svelte";

  interface Props {
    section: WikiSectionEntry;
    profile: WikiProfile;
    // Trường của mục này, gồm cả trường đang ẩn.
    attributes: readonly WikiAttribute[];
    hidden: readonly string[];
    profiles: readonly WikiProfile[];
    typeNames: (profile: WikiProfile) => string;
    lang: string;
    readOnly: boolean;
    expanded: boolean;
    // Nội dung mục do nơi dùng vẽ, thay cho bài, trường và mục viết tại chỗ của bản mẫu (phiếu P-E31).
    content?: Snippet;
    // Hai lệnh dời mục của ⋯; bỏ trống thì không có.
    moves?: readonly MenuItem[];
    onmove?: (command: string) => void;
    onexpand: () => void;
    onbody: (content: DocContent) => void;
    onvalue: (attributeId: string, value: string) => void;
    onitem: (item: SectionItem) => void;
    // Bỏ trống thì không có lệnh tương ứng.
    onhide?: (attribute: WikiAttribute) => void;
    onshow: (attribute: WikiAttribute) => void;
    onsplit?: (item: TextItem) => void;
    onquote?: () => void;
    ondrop: () => void;
    onopen: (id: string) => void;
  }

  let {
    section,
    profile,
    attributes,
    hidden,
    profiles,
    typeNames,
    lang,
    readOnly,
    expanded,
    content,
    moves = [],
    onmove,
    onexpand,
    onbody,
    onvalue,
    onitem,
    onhide,
    onshow,
    onsplit,
    onquote,
    ondrop,
    onopen,
  }: Props = $props();

  const id = $props.id();
  let card = $state<HTMLElement>();

  const code = $derived(section.section_code);
  const items = $derived(profile.items[code] ?? []);
  const splittable = $derived(items.find((item) => item.kind === "text"));
  const shown = $derived(
    attributes.filter(({ attribute_id }) => !hidden.includes(attribute_id)),
  );
  const concealed = $derived(
    attributes.filter(({ attribute_id }) => hidden.includes(attribute_id)),
  );
  const filled = $derived(
    shown.filter(({ attribute_id }) => profile.values[attribute_id]?.trim()),
  );

  const commands = $derived<MenuItem[]>([
    ...moves,
    ...(splittable && onsplit
      ? [{ id: "split", label: t("wiki_edit.split.menu"), disabled: readOnly }]
      : []),
    ...(onquote
      ? [{ id: "quote", label: t("wiki_edit.quote_menu"), disabled: readOnly }]
      : []),
    {
      id: "drop",
      label: t("wiki_edit.remove_section"),
      disabled: readOnly,
      separatorBefore: true,
    },
  ]);

  function run(command: string): void {
    if (command === "split" && splittable) onsplit?.(splittable);
    else if (command === "quote") onquote?.();
    else if (command === "drop") ondrop();
    else onmove?.(command);
  }

  // Cuộn tới đầu mục và đưa focus vào tiêu đề, để Tab đi tiếp từ mục này.
  export function reveal(): void {
    const heading = card?.querySelector("h2");
    heading?.scrollIntoView({ block: "start" });
    heading?.focus({ preventScroll: true });
  }

  // Mở mục để viết ngay từ đầu; kho không sửa được thì chỉ đi tới đầu mục.
  export async function enter(): Promise<void> {
    if (readOnly) {
      reveal();
      return;
    }
    await expand();
    card?.querySelector("h2")?.scrollIntoView({ block: "start" });
    const { activeElement } = card?.ownerDocument ?? {};
    if (activeElement instanceof HTMLInputElement)
      activeElement.setSelectionRange(0, 0);
  }

  async function expand(): Promise<void> {
    onexpand();
    await tick();
    // Mục chỉ có trường đọc từ nơi khác thì không có ô nào để gõ: focus vào tiêu đề.
    const entry =
      card?.querySelector<HTMLElement>(
        "[contenteditable='true'], input:enabled",
      ) ?? card?.querySelector("h2");
    entry?.focus();
  }
</script>

{#snippet dots()}<span aria-hidden="true">⋯</span>{/snippet}

<section
  bind:this={card}
  class="card"
  class:empty={!expanded}
  aria-labelledby={id}
  data-section={code}
>
  <header>
    <h2 {id} tabindex="-1">{section.name}</h2>
    {#if !expanded}
      <button
        type="button"
        class="add"
        disabled={readOnly}
        aria-label={t("wiki_edit.add_to", { section: section.name })}
        onclick={expand}
      >
        {t("wiki_edit.add")}
      </button>
    {/if}
    <MenuButton
      label={t("wiki_edit.section_menu", { section: section.name })}
      items={commands}
      onselect={run}
    >
      {@render dots()}
    </MenuButton>
  </header>
  {#if expanded && content}
    {@render content()}
  {:else if expanded}
    {#if profile.mode === "draft"}
      <BodyEditor
        content={profile.bodies[code]}
        label={t("wiki_edit.body", { section: section.name })}
        {lang}
        {readOnly}
        onchange={onbody}
      />
      {#each filled as attribute (attribute.attribute_id)}
        <p class="value">
          <b>{t("wiki_edit.field_value", { field: attribute.name })}</b>
          {profile.values[attribute.attribute_id]}
          {#if attribute.source === "relation"}
            <small>{t("wiki_edit.from_relation")}</small>
          {/if}
        </p>
      {/each}
    {:else if shown.length > 0}
      <div class="fields">
        {#each shown as attribute (attribute.attribute_id)}
          {@const value = profile.values[attribute.attribute_id] ?? ""}
          <div
            class="field"
            role="group"
            aria-label={attribute.name}
            data-field={attribute.attribute_id}
          >
            {#if attribute.source === "typed"}
              <TextField
                label={attribute.name}
                {value}
                disabled={readOnly}
                oninput={(next: string) =>
                  onvalue(attribute.attribute_id, next)}
              />
            {:else}
              <div class="derived">
                <span class="name">
                  {attribute.name}
                  <small>
                    {t(
                      attribute.source === "relation"
                        ? "wiki_edit.from_relation"
                        : "wiki_edit.computed",
                    )}
                  </small>
                </span>
                <span class:none={!value}>
                  {value || t("wiki_edit.no_value")}
                </span>
              </div>
            {/if}
            {#if onhide}
              <MenuButton
                label={t("wiki_edit.field_menu", { field: attribute.name })}
                items={[
                  {
                    id: "hide",
                    label: t("wiki_edit.hide_field"),
                    disabled: readOnly,
                  },
                ]}
                onselect={() => onhide(attribute)}
              >
                {@render dots()}
              </MenuButton>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
    {#each items as item (item.item_id)}
      {#if item.kind === "text"}
        {#if profile.mode === "draft"}
          <p class="value"><b>{item.title}.</b> {item.text}</p>
        {:else}
          <TextField
            label={item.title}
            value={item.text}
            disabled={readOnly}
            oninput={(text: string) => onitem({ ...item, text })}
          />
        {/if}
      {:else}
        {@const source = profiles.find((entry) => entry.id === item.profile_id)}
        {#if source}
          <QuoteLine
            {source}
            types={typeNames(source)}
            onopen={() => onopen(source.id)}
          />
        {/if}
      {/if}
    {/each}
    {#each concealed as attribute (attribute.attribute_id)}
      <div class="gone" data-concealed={attribute.attribute_id}>
        <span>{t("wiki_edit.hidden", { field: attribute.name })}</span>
        <button
          type="button"
          class="add"
          disabled={readOnly}
          aria-label={t("wiki_edit.show_again_named", { name: attribute.name })}
          onclick={() => onshow(attribute)}
        >
          {t("wiki_edit.show_again")}
        </button>
      </div>
    {/each}
  {/if}
</section>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .card.empty {
    padding-block: var(--space-1);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  h2 {
    flex: 1;
    margin: 0;
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: 0.04em;
    line-height: var(--line-height-label);
    text-transform: uppercase;
    color: var(--color-text-muted);
    outline-offset: var(--focus-ring-width);
  }

  .card :global(:is(h2, input, button)) {
    scroll-margin-block-start: var(--bar-offset);
  }

  /* ⋯ là nút chìm (A23 `.btn.ghost`), để nhiều nút cùng lúc không làm dày thẻ. */
  .card :global([aria-haspopup="menu"]:not(:hover)) {
    border-color: transparent;
    background: transparent;
  }

  .add {
    min-block-size: var(--space-5);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    cursor: pointer;
  }

  .add:hover:enabled {
    background: var(--color-selected);
  }

  .add:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .add:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .value {
    margin: 0;
  }

  small,
  .none {
    color: var(--color-text-muted);
  }

  small {
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3) var(--space-4);
  }

  .field {
    display: flex;
    align-items: end;
    gap: var(--space-1);
  }

  .field > :global(:first-child) {
    flex: 1;
    min-inline-size: 0;
  }

  .derived {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .name {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
  }

  .gone {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 var(--space-2);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-control);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
</style>
