<!-- Trang soạn hồ sơ Wiki (A15 §1–3, mật độ theo A23 §3), dùng cho cả hồ sơ mới và hồ sơ đã có.
     Không tự đọc dữ liệu: mọi thay đổi đi qua các hàm nhận vào (phiếu P-B66). -->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import type { DocContent } from "../../editor/create-editor";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import DroppedLine from "./DroppedLine.svelte";
  import { guardRoute } from "../../shell/leave-guard";
  import {
    addItem,
    dropSection,
    findSameName,
    isBlank,
    newId,
    removeItem,
    replaceItem,
    sectionHasContent,
    setBody,
    setMode,
    setType,
    setValue,
    showSection,
    type Naming,
    type ProfileEdit,
    type SectionItem,
    type TextItem,
    type WikiAttribute,
    type WikiProfile,
    type WikiSectionEntry,
    type WikiTypeEntry,
    type WritingMode,
  } from "./profile";
  import ProfilePicker from "./ProfilePicker.svelte";
  import { moveItems, moveStep } from "./section-move";
  import SectionCard from "./SectionCard.svelte";

  interface Props {
    profile: WikiProfile;
    naming?: Naming;
    situation: ViewState;
    // Mã mục cần mở và đặt con trỏ vào, từ `section` của địa chỉ.
    startSection?: string;
    types: readonly WikiTypeEntry[];
    // Mục và trường của các mô-đun đang bật, theo thứ tự hiện.
    sections: readonly WikiSectionEntry[];
    attributes?: readonly WikiAttribute[];
    // Hồ sơ đã vào danh sách của Truyện. Bỏ trống thì không có Trích dẫn.
    profiles?: readonly WikiProfile[];
    // ID trường đang ẩn ở cả Truyện.
    hidden?: readonly string[];
    lang?: string;
    // Không sửa được vì lý do khác tình trạng kho, ví dụ Wiki đang tắt hay hồ sơ ở Lưu trữ (phiếu P-E31).
    locked?: boolean;
    // Nút trên thanh, phần đầu trang và nội dung mục của màn thật.
    lead?: Snippet;
    content?: Snippet<[WikiSectionEntry]>;
    // Mục có gì để hiện không; bỏ trống thì xét bài, trường và mục viết tại chỗ của `profile`.
    hasContent?: (code: string) => boolean;
    // Danh sách mục không chia nhóm khi nơi dùng không biết mục nào thuộc nhãn nào.
    grouped?: boolean;
    onmove?: (code: string, step: -1 | 1) => void;
    onedit: (id: string, update: ProfileEdit) => void;
    onhide?: (attributeId: string, hidden: boolean) => void;
    // Tách mục viết tại chỗ thành hồ sơ loại `typeCode`; trả hàm hoàn tác.
    onsplit?: (
      profileId: string,
      sectionCode: string,
      item: TextItem,
      typeCode: string,
    ) => () => void;
    onopen?: (id: string) => void;
  }

  let {
    profile,
    naming,
    situation,
    startSection,
    types,
    sections,
    attributes = [],
    profiles,
    hidden = [],
    lang = "",
    locked = false,
    lead,
    content,
    hasContent,
    grouped = true,
    onmove,
    onedit,
    onhide,
    onsplit,
    onopen,
  }: Props = $props();

  // Gợi ý loại khi tách (A15 §3 «Tách và gộp»: kỹ năng, năng lực → Hệ thống, quy tắc).
  const DEFAULT_SPLIT_TYPE = "system";
  const MODES = [
    { value: "draft", label: t("wiki_edit.mode.draft") },
    { value: "fields", label: t("wiki_edit.mode.fields") },
  ] as const;

  const readOnly = $derived(
    locked || situation === "read_only" || situation === "locked",
  );
  let page = $state<HTMLDivElement>();
  let retried = $state(false);

  let name = $state(untrack(() => profile.title));
  const unlisted = $derived(naming !== undefined && !naming.listed);
  const sameName = $derived(
    unlisted ? findSameName(name, profiles ?? [], profile.id) : undefined,
  );

  const has = (code: string) =>
    hasContent?.(code) ?? sectionHasContent(profile, code, attributes);
  // Mục đã mở thì ở yên khi tác giả xóa hết chữ, không thu lại giữa lúc gõ.
  const expanded = new SvelteSet<string>(
    untrack(() => profile.sections.filter(has)),
  );
  const cards: Record<
    string,
    { reveal(): void; enter(): Promise<void> } | undefined
  > = $state({});

  const rows = $derived(
    sections.filter(
      ({ section_code: code }) =>
        profile.sections.includes(code) || profile.dropped.includes(code),
    ),
  );
  const dropped = $derived(
    rows.filter(({ section_code }) => profile.dropped.includes(section_code)),
  );
  const present = $derived(
    rows.filter(({ section_code }) => profile.sections.includes(section_code)),
  );

  // Theo thứ tự gắn: nhãn đầu là nhãn chính (A15 §3 «Đầu hồ sơ»).
  const typeNames = (entry: WikiProfile) =>
    entry.types
      .flatMap(
        (code) => types.find(({ type_code }) => type_code === code) ?? [],
      )
      .map(({ name: typeName }) => typeName)
      .join(", ");

  function typeSuffix(entry: WikiProfile): string {
    const names = typeNames(entry);
    return names ? t("wiki_edit.same_name.types", { types: names }) : "";
  }

  const groups = $derived.by(() => {
    const own = ({ applies_to }: WikiSectionEntry) =>
      applies_to.some((code) => profile.types.includes(code));
    const common = ({ applies_to }: WikiSectionEntry) =>
      applies_to.includes("*");
    return {
      shared: sections.filter(common),
      own: sections.filter((entry) => !common(entry) && own(entry)),
      other: sections.filter((entry) => !common(entry) && !own(entry)),
    };
  });

  let typesOpen = $state(false);
  let sectionsOpen = $state(false);
  let otherShown = $state(false);
  let otherGroup = $state<HTMLDivElement>();
  let discardOpen = $state(false);
  // Đi tiếp tới nơi tác giả định sang khi đồng ý bỏ trang mới.
  let proceed: () => void = () => undefined;
  let quoteOpen = $state(untrack(() => situation === "no_match"));
  let quoteSection = $state(untrack(() => profile.sections[0] ?? ""));
  let splitOpen = $state(false);
  let splitting = $state<{ section: WikiSectionEntry; item: TextItem }>();
  let splitType = $state(DEFAULT_SPLIT_TYPE);

  const menu = $derived<MenuItem[]>([
    { id: "types", label: t("wiki_edit.menu.types"), disabled: readOnly },
    { id: "sections", label: t("wiki_edit.menu.sections"), disabled: readOnly },
    ...present.map(({ section_code, name: section }, index) => ({
      id: `go:${section_code}`,
      label: t("wiki_edit.menu.go", { section }),
      separatorBefore: index === 0,
    })),
  ]);

  const edit = (update: ProfileEdit) => onedit(profile.id, update);

  function runMenu(id: string): void {
    if (id === "types") typesOpen = true;
    else if (id === "sections") sectionsOpen = true;
    else cards[id.slice("go:".length)]?.reveal();
  }

  function create(): void {
    const title = name.trim();
    if (!naming || naming.listed || readOnly || !title) return;
    name = title;
    naming.oncreate(title);
    showToast({ message: t("wiki_edit.created", { title }) });
  }

  // Đang trùng tên thì chờ tác giả chọn ở dải báo.
  function settleName(): void {
    if (!sameName) create();
  }

  let composing = false;
  let left = false;
  onDestroy(() => (left = true));

  // Chỉ tạo khi tác giả bấm sang chỗ khác trong trang. Đổi cửa sổ thì ô vẫn là phần tử đang chọn của trang; bấm
  // lối đi nơi khác thì focus sang phần tử ngoài trang; đang ghép vần thì tên chưa xong.
  async function leaveName(
    event: FocusEvent & { currentTarget: HTMLInputElement },
  ): Promise<void> {
    const { currentTarget: input, relatedTarget: next } = event;
    const switchedWindow = input.ownerDocument.activeElement === input;
    const outside = next instanceof Node && !page?.contains(next);
    if (composing || switchedWindow || outside) return;
    // Rời tuyến thì ô bị gỡ và cũng nhận blur, trước khi trang kịp báo hủy: chờ một nhịp mới biết.
    await tick();
    if (!left) settleName();
  }

  onMount(() => {
    if (startSection) void openSection(startSection);
    const view = page?.ownerDocument.defaultView;
    if (!naming || !view) return;
    return guardRoute(
      view,
      () => unlisted && !isBlank(profile),
      (go) => {
        proceed = go;
        discardOpen = true;
      },
    );
  });

  // Mục từ địa chỉ: mã lạ, không áp cho nhãn của hồ sơ hoặc thuộc tính năng đang tắt thì bỏ qua.
  async function openSection(code: string): Promise<void> {
    const entry = sections.find(({ section_code }) => section_code === code);
    const applies = entry?.applies_to.some(
      (type) => type === "*" || profile.types.includes(type),
    );
    if (!applies) return;
    if (!profile.sections.includes(code)) {
      if (readOnly) return;
      show(code);
    }
    await tick();
    await cards[code]?.enter();
  }

  // Nút vừa bấm biến mất theo nội dung: đưa focus tới chỗ đầu tiên tìm thấy để làm tiếp bằng bàn phím, cuối cùng
  // là nút Mục Wiki.
  async function focusNext(...selectors: string[]): Promise<void> {
    await tick();
    for (const selector of [...selectors, ".bar [aria-haspopup='menu']"]) {
      const target = page?.querySelector<HTMLElement>(selector);
      if (!target) continue;
      target.focus();
      return;
    }
  }

  const headingOf = (code: string) => `[data-section="${code}"] h2`;

  function closeTypes(): void {
    typesOpen = false;
    // Bỏ hết nhãn thì nút «+ Loại» đã mở hộp không còn.
    if (profile.types.length === 0) void focusNext();
  }

  function show(code: string): void {
    edit(showSection(code));
    if (has(code)) expanded.add(code);
  }

  function drop({ section_code: code, name: section }: WikiSectionEntry): void {
    const { id } = profile;
    const save = onedit;
    save(id, dropSection(code, has(code)));
    showToast({
      message: t("wiki_edit.dropped_toast", { section }),
      onundo: () => {
        save(id, showSection(code));
        void focusNext(headingOf(code));
      },
    });
    void focusNext(`[data-dropped="${code}"] button`);
  }

  function showField(
    { attribute_id, section_code }: WikiAttribute,
    setHidden = onhide,
  ): void {
    setHidden?.(attribute_id, false);
    void focusNext(
      `[data-field="${attribute_id}"] :is(input:enabled, button)`,
      headingOf(section_code),
    );
  }

  function hideField(attribute: WikiAttribute): void {
    const { attribute_id, name: field } = attribute;
    // Hoàn tác có thể bấm khi đã rời trang, lúc đó không đọc lại được hàm nhận vào.
    const setHidden = onhide;
    setHidden?.(attribute_id, true);
    showToast({
      message: t("wiki_edit.hidden_toast", { field }),
      onundo: () => showField(attribute, setHidden),
    });
    void focusNext(`[data-concealed="${attribute_id}"] button`);
  }

  function quote(source: WikiProfile): void {
    const { id } = profile;
    const save = onedit;
    const code = quoteSection;
    const item_id = newId();
    expanded.add(code);
    save(id, addItem(code, { kind: "quote", item_id, profile_id: source.id }));
    showToast({
      message: t("wiki_edit.quote_toast", { title: source.title }),
      onundo: () => save(id, removeItem(code, item_id)),
    });
  }

  function split(): void {
    if (!splitting || !onsplit) return;
    const { section, item } = splitting;
    splitOpen = false;
    showToast({
      message: t("wiki_edit.split.done", { title: item.title }),
      onundo: onsplit(profile.id, section.section_code, item, splitType),
    });
  }
</script>

{#snippet sameNameText(match: NonNullable<typeof sameName>)}
  {t(match.main ? "wiki_edit.same_name.main" : "wiki_edit.same_name.alias", {
    title: match.profile.title,
    name: name.trim(),
    types: typeSuffix(match.profile),
  })}
{/snippet}

{#snippet sectionChecks(title: string, entries: readonly WikiSectionEntry[])}
  <fieldset>
    <legend>{title}</legend>
    {#each entries as { section_code: code, name: label } (code)}
      <Checkbox
        {label}
        checked={profile.sections.includes(code)}
        onchange={(on: boolean) =>
          on ? show(code) : edit(dropSection(code, has(code)))}
      />
    {/each}
  </fieldset>
{/snippet}

<div class="page" bind:this={page}>
  <div class="bar" role="toolbar" aria-label={t("wiki_edit.bar")}>
    <span class="mark" aria-hidden="true">
      <svg viewBox="0 0 24 24">
        <path
          d="M12 12a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7ZM5 20a7 7 0 0 1 14 0"
        />
      </svg>
    </span>
    <h1 title={unlisted ? undefined : profile.title}>
      {unlisted ? t("wiki_edit.new_title") : profile.title}
    </h1>
    {#if present.length > 0}
      <SegmentedControl
        label={t("wiki_edit.mode")}
        options={MODES}
        value={profile.mode}
        onchange={(mode: WritingMode) => edit(setMode(mode))}
      />
    {/if}
    <MenuButton label={t("wiki_edit.menu")} items={menu} onselect={runMenu}>
      {t("wiki_edit.menu")} <span aria-hidden="true">▾</span>
    </MenuButton>
  </div>

  {#if !retried}
    <ViewStateNotice
      state={situation}
      onretry={() => {
        retried = true;
        void focusNext();
      }}
    />
  {/if}

  {#if naming}
    <!-- Ô giữ chỗ sau khi hồ sơ vào danh sách, để nút tác giả đang bấm không dời đi khi ô mất focus.
         Đổi tên hồ sơ đã có thuộc P-B67. -->
    <input
      class="name"
      type="text"
      aria-label={t("wiki_edit.name")}
      placeholder={t("wiki_edit.name")}
      readonly={readOnly || naming.listed}
      bind:value={name}
      onblur={leaveName}
      oncompositionstart={() => (composing = true)}
      oncompositionend={() => (composing = false)}
      onkeydown={(event) => {
        if (event.key === "Enter" && !isComposing(event)) settleName();
      }}
    />
  {/if}

  {#if sameName}
    <div class="same" role="status">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 4 2.5 20h19L12 4ZM12 10v4M12 17h.01" />
      </svg>
      <span>
        {@render sameNameText(sameName)}
      </span>
      <Button
        label={t("wiki_edit.same_name.open")}
        onclick={() => sameName && onopen?.(sameName.profile.id)}
      />
      <Button
        label={t("wiki_edit.same_name.create")}
        variant="primary"
        disabled={readOnly}
        onclick={() => {
          create();
          void focusNext(".name");
        }}
      />
    </div>
  {/if}

  {#if profile.types.length > 0}
    <div class="types">
      <span>{t("wiki_edit.types", { types: typeNames(profile) })}</span>
      <button
        type="button"
        class="link"
        disabled={readOnly}
        onclick={() => (typesOpen = true)}
      >
        {t("wiki_edit.add_type")}
      </button>
    </div>
  {/if}

  {@render lead?.()}

  {#each present as section, index (section.section_code)}
    {@const code = section.section_code}
    <SectionCard
      bind:this={cards[code]}
      {section}
      {profile}
      attributes={attributes.filter(
        ({ section_code }) => section_code === code,
      )}
      {hidden}
      profiles={profiles ?? []}
      {typeNames}
      {lang}
      {readOnly}
      content={content && body}
      moves={onmove
        ? moveItems(
            present.map(({ name: label }) => label),
            index,
            readOnly,
          )
        : []}
      onmove={(command: string) => {
        const step = moveStep(command);
        if (step) onmove?.(code, step);
      }}
      expanded={expanded.has(code) || has(code)}
      onexpand={() => expanded.add(code)}
      onbody={(content: DocContent) => {
        expanded.add(code);
        edit(setBody(code, content));
      }}
      onvalue={(attributeId: string, value: string) => {
        expanded.add(code);
        edit(setValue(attributeId, value));
      }}
      onitem={(item: SectionItem) => edit(replaceItem(code, item))}
      onhide={onhide && hideField}
      onshow={(attribute: WikiAttribute) => showField(attribute)}
      onsplit={onsplit &&
        ((item: TextItem) => {
          splitting = { section, item };
          splitType = DEFAULT_SPLIT_TYPE;
          splitOpen = true;
        })}
      onquote={profiles &&
        (() => {
          quoteSection = code;
          quoteOpen = true;
        })}
      ondrop={() => drop(section)}
      onopen={(id: string) => onopen?.(id)}
    />
    {#snippet body()}{@render content?.(section)}{/snippet}
  {/each}
  {#if dropped.length > 0}
    <DroppedLine
      entries={dropped.map(({ section_code, name: label }) => ({
        code: section_code,
        name: label,
      }))}
      {readOnly}
      onshow={(code: string) => {
        show(code);
        void focusNext(headingOf(code));
      }}
    />
  {/if}
  {#if rows.length === 0}
    <p class="blank">{t("wiki_edit.blank")}</p>
  {/if}
</div>

<Dialog
  bind:open={typesOpen}
  title={t("wiki_edit.types.title")}
  oncancel={closeTypes}
>
  <fieldset>
    {#each types as { type_code: code, name: label } (code)}
      <Checkbox
        {label}
        checked={profile.types.includes(code)}
        onchange={(on: boolean) => edit(setType(code, on))}
      />
    {/each}
  </fieldset>
  {#snippet footer()}
    <Button
      label={t("wiki_edit.done")}
      variant="primary"
      onclick={closeTypes}
    />
  {/snippet}
</Dialog>

<Dialog
  bind:open={sectionsOpen}
  title={t("wiki_edit.sections.title")}
  size="medium"
>
  <div class="groups">
    {@render sectionChecks(
      t(grouped ? "wiki_edit.sections.shared" : "wiki_edit.sections.all"),
      groups.shared,
    )}
    {#if !grouped}
      <!-- Kho thật chỉ trả mục hợp với nhãn của hồ sơ (phiếu P-E31). -->
    {:else if groups.own.length > 0}
      {@render sectionChecks(t("wiki_edit.sections.own"), groups.own)}
    {:else}
      <p class="hint">{t("wiki_edit.sections.own_empty")}</p>
    {/if}
    {#if !grouped}
      {#if profile.types.length === 0}
        <p class="hint">{t("wiki_edit.sections.own_empty")}</p>
      {/if}
    {:else if otherShown}
      <div bind:this={otherGroup}>
        {@render sectionChecks(t("wiki_edit.sections.other"), groups.other)}
      </div>
    {:else}
      <div>
        <Button
          label={t("wiki_edit.sections.other_show")}
          onclick={async () => {
            otherShown = true;
            await tick();
            otherGroup?.querySelector("input")?.focus();
          }}
        />
      </div>
    {/if}
  </div>
  {#snippet footer()}
    <Button
      label={t("wiki_edit.done")}
      variant="primary"
      onclick={() => (sectionsOpen = false)}
    />
  {/snippet}
</Dialog>

<Dialog bind:open={discardOpen} title={t("wiki_edit.discard.title")}>
  <p>{t("wiki_edit.discard.body")}</p>
  {#snippet footer()}
    <Button
      label={t("wiki_edit.discard.stay")}
      onclick={() => (discardOpen = false)}
    />
    <Button
      label={t("wiki_edit.discard.confirm")}
      variant="primary"
      onclick={() => {
        discardOpen = false;
        proceed();
      }}
    />
  {/snippet}
</Dialog>

<Dialog
  bind:open={splitOpen}
  title={t("wiki_edit.split.title", { title: splitting?.item.title ?? "" })}
>
  <p class="hint">{profile.title} › {splitting?.section.name}</p>
  <p>{t("wiki_edit.split.body")}</p>
  <Dropdown
    label={t("wiki_edit.split.type")}
    options={types.map(({ type_code, name: label }) => ({
      value: type_code,
      label,
    }))}
    bind:value={splitType}
  />
  {#snippet footer()}
    <Button label={t("wiki_edit.cancel")} onclick={() => (splitOpen = false)} />
    <Button
      label={t("wiki_edit.split.confirm")}
      variant="primary"
      onclick={split}
    />
  {/snippet}
</Dialog>

<ProfilePicker
  bind:open={quoteOpen}
  profiles={(profiles ?? []).filter(({ id }) => id !== profile.id)}
  {typeNames}
  initialQuery={situation === "no_match"
    ? t("wiki_edit.pick.no_match_sample")
    : ""}
  onpick={quote}
/>

<style>
  .page {
    /* Phần trên của trang bị thanh dính che; đích cuộn và con trỏ phải dừng dưới mức này. */
    --bar-offset: calc(var(--control-height) + var(--space-6));

    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: calc(var(--space-8) * 11);
    margin-inline: auto;
    /* Thông báo nổi che mép dưới: chừa chỗ để dòng cuối cuộn lên trên nó được. */
    --toast-offset: calc(var(--space-8) * 2);
    padding: 0 var(--space-4) var(--toast-offset);
  }

  .bar {
    position: sticky;
    inset-block-start: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-block-start: 0;
    border-radius: 0 0 var(--radius-control) var(--radius-control);
    background: var(--color-paper);
  }

  .mark {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: var(--control-height);
    block-size: var(--control-height);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    color: var(--color-accent);
  }

  svg {
    inline-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
  }

  h1 {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
    overflow: hidden;
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    margin-block-start: var(--space-4);
    padding: var(--space-1) 0;
    border: 0;
    border-block-end: var(--border-width) solid var(--color-line);
    background: transparent;
    color: var(--color-text);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    scroll-margin-block-start: var(--bar-offset);
  }

  .name::placeholder {
    color: var(--color-text-muted);
  }

  .name:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .same {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warm) 28%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
  }

  .same span {
    flex: 1;
  }

  .same svg {
    flex: none;
    color: var(--color-warm);
  }

  .types,
  .hint,
  .blank {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .types {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .blank {
    margin: var(--space-4) 0;
    font-size: var(--font-size-body);
  }

  .hint {
    margin: 0;
  }

  .link {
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

  .link:hover:enabled {
    background: var(--color-selected);
  }

  .link:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .link:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .groups {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  fieldset {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-1) var(--space-3);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    margin-block-end: var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
  }
</style>
