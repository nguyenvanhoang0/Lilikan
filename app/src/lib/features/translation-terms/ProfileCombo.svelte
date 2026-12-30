<!-- Ô chọn hồ sơ Wiki của hộp Thêm, Sửa (phiếu P-E12; A28 dropdown có ô lọc). Chỉ tải trang đầu khi mở; gõ thì lọc
     trang đó và tìm thêm theo tên ở lõi. Bỏ hồ sơ Dùng chung vì lõi chỉ nhận hồ sơ của Truyện. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
  import Floating from "../../ui/overlay/Floating.svelte";
  import { isComposing, stepIndex } from "../../ui/overlay/keyboard";
  import { errorText } from "./labels";
  import type { PickedProfile, TermCommands } from "./terms";

  interface Option {
    readonly profile: PickedProfile | null;
    readonly label: string;
    readonly description: string;
  }

  interface Props {
    commands: TermCommands;
    story: StoryId;
    value: PickedProfile | null;
    // Mở sẵn danh sách khi hộp vừa hiện.
    startOpen: boolean;
  }

  let { commands, story, value = $bindable(), startOpen }: Props = $props();

  const id = $props.id();
  const listId = `${id}-list`;
  const label = t("translation_terms.dialog.profile");
  let trigger = $state<HTMLButtonElement>();
  let filter = $state<HTMLInputElement>();
  let open = $state(false);
  let query = $state("");
  let active = $state(0);
  let loaded = $state.raw<readonly WikiProfileListItem[]>();
  let typeNames = $state.raw<ReadonlyMap<string, string>>(new Map());
  // Hồ sơ lõi tìm thấy ngoài trang đầu, cho đúng chữ đang gõ.
  let found = $state.raw<readonly (PickedProfile & { types: string[] })[]>([]);
  let matched = $state.raw<ReadonlySet<string>>(new Set());
  let error = $state("");
  let searches = 0;

  const describe = (types: readonly string[]): string =>
    types.map((code) => typeNames.get(code) ?? code).join(" · ");

  const options = $derived.by((): Option[] => {
    const needle = foldVi(query.trim());
    const listed = (loaded ?? [])
      .filter(
        ({ id: profileId, title, shared, other_names }) =>
          !shared &&
          (!needle ||
            matched.has(profileId) ||
            [title, ...other_names.map(({ text }) => text)].some((name) =>
              foldVi(name).includes(needle),
            )),
      )
      .map(({ id: profile_id, title, types }) => ({
        profile: { profile_id, title },
        label: title,
        description: describe(types),
      }));
    // Lượt tìm xong trước trang đầu chưa biết trang đó có gì: bỏ hồ sơ trang đầu đã có (P-E70).
    const known = new Set(loaded?.map(({ id: listedId }) => listedId));
    const extra = found
      .filter(({ profile_id }) => !known.has(profile_id))
      .map(({ profile_id, title, types }) => ({
        profile: { profile_id, title },
        label: title,
        description: describe(types),
      }));
    const none = {
      profile: null,
      label: t("translation_terms.dialog.no_profile"),
      description: "",
    };
    return needle ? [...listed, ...extra] : [none, ...listed];
  });

  async function loadFirstPage(): Promise<void> {
    error = "";
    try {
      const page = await commands.wikiProfileList({ scope_id: story });
      typeNames = new Map(page.types?.map(({ code, name }) => [code, name]));
      loaded = page.items;
    } catch (cause) {
      error = errorText(cause);
    }
  }

  async function search(): Promise<void> {
    const run = ++searches;
    const text = query.trim();
    found = [];
    matched = new Set();
    if (!text) return;
    try {
      const { matches } = await commands.wikiProfileFind({
        scope_id: story,
        text,
      });
      const ids = new Set(matches.map(({ profile_id }) => profile_id));
      const known = new Set(loaded?.map(({ id: listedId }) => listedId));
      const others = await Promise.all(
        [...ids]
          .filter((profile_id) => !known.has(profile_id))
          .map((profile_id) => commands.wikiProfileGet({ profile_id })),
      );
      if (run !== searches) return;
      matched = ids;
      found = others
        .filter(({ shared }) => !shared)
        .map(({ id: profile_id, title, type_codes }) => ({
          profile_id,
          title,
          types: type_codes,
        }));
      error = "";
    } catch (cause) {
      if (run === searches) error = errorText(cause);
    }
  }

  async function show(): Promise<void> {
    if (open) return;
    query = "";
    found = [];
    matched = new Set();
    active = 0;
    open = true;
    if (!loaded) void loadFirstPage();
    await tick();
    filter?.focus();
  }

  function close(): void {
    open = false;
    searches += 1;
    trigger?.focus();
  }

  function choose(option: Option | undefined): void {
    if (!option) return;
    value = option.profile;
    close();
  }

  function onInput(event: Event): void {
    active = 0;
    // Đang ghép chữ thì lọc theo chữ hiện có, còn lõi chỉ được hỏi khi bộ gõ đã chốt vần.
    if (!(event instanceof InputEvent && event.isComposing)) void search();
  }

  function onListKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      active = stepIndex(options.length, active, event.key);
      void tick().then(() =>
        trigger?.ownerDocument
          .getElementById(`${id}-option-${active}`)
          ?.scrollIntoView({ block: "nearest" }),
      );
    } else if (event.key === "Enter") {
      event.preventDefault();
      event.stopPropagation();
      choose(options[active]);
    } else if (event.key === "Tab") {
      close();
    }
  }

  onMount(() => {
    if (untrack(() => startOpen)) void show();
  });
</script>

<div class="row">
  <span aria-hidden="true">{label}</span>
  <button
    bind:this={trigger}
    type="button"
    class="trigger"
    aria-label={t("translation_terms.dialog.profile_value", {
      name: value?.title ?? t("translation_terms.dialog.no_profile"),
    })}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-controls={listId}
    onclick={() => (open ? close() : void show())}
  >
    <span class="value">
      {value?.title ?? t("translation_terms.dialog.no_profile")}
    </span>
    <svg viewBox="0 0 12 12" aria-hidden="true">
      <path d="M3 4.5 6 7.5 9 4.5" />
    </svg>
  </button>
</div>

<Floating
  {open}
  anchor={trigger}
  matchAnchorWidth
  trackSize
  returnFocus={trigger}
  onDismiss={() => (open = false)}
>
  <input
    bind:this={filter}
    bind:value={query}
    class="filter"
    type="text"
    role="combobox"
    aria-label={t("translation_terms.dialog.profile_filter")}
    placeholder={t("ui.overlay.dropdown.filter_placeholder")}
    aria-expanded="true"
    aria-controls={listId}
    aria-autocomplete="list"
    aria-activedescendant={options[active]
      ? `${id}-option-${active}`
      : undefined}
    oninput={onInput}
    oncompositionend={() => void search()}
    onkeydown={onListKeydown}
  />
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <ul id={listId} role="listbox" aria-label={label} tabindex="-1">
    {#each options as option, index (option.profile?.profile_id ?? "")}
      <!-- Focus ở ô lọc (aria-activedescendant); mục chỉ nhận chuột. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li
        id={`${id}-option-${index}`}
        role="option"
        aria-selected={option.profile?.profile_id === value?.profile_id}
        class:active={index === active}
        onclick={() => choose(option)}
        onpointermove={() => (active = index)}
      >
        <span>{option.label}</span>
        {#if option.description}<small>{option.description}</small>{/if}
      </li>
    {:else}
      <li class="empty" role="presentation">
        {t("ui.overlay.dropdown.no_match")}
      </li>
    {/each}
  </ul>
</Floating>

<style>
  .row {
    display: grid;
    grid-template-columns: calc(var(--space-8) * 2) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-soft);
    font-size: var(--font-size-secondary);
  }

  .trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-inline-size: 0;
    block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  .trigger:focus-visible,
  .filter:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .value {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex: none;
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .filter {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: var(--control-height);
    margin-block-end: var(--space-1);
    padding: 0 var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    color: var(--color-text);
    font: inherit;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li[role="option"] {
    display: flex;
    flex-direction: column;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  li.active {
    background: var(--color-selected);
  }

  li[aria-selected="true"] {
    font-weight: var(--font-weight-strong);
  }

  small,
  .empty {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
  }

  .empty {
    padding: var(--space-2);
  }

  .error {
    margin: 0 0 var(--space-1);
    color: var(--color-error-text);
    font-size: var(--font-size-label);
  }
</style>
