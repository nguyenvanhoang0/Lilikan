<!-- Trang đọc một hồ sơ Wiki theo tám nhóm (phiếu P-B65; thẻ mục `.sc` của A23 §3, hàng trường `.hs-it` của A9).
     Thanh mốc và Góc nhìn thuộc đợt 4 nên chưa vẽ; mỗi trường có một giá trị. -->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import { pageScroller } from "../../shell/scroll-pane";
  import type { ViewState } from "../../shell/view-state";
  import type { ToolOff } from "../../shell/tool-off";
  import ToolOffNotice from "../../shell/ToolOffNotice.svelte";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { applicableGroups, type WikiGroupCode } from "./browse";
  import { otherNameText, sourceText, typeNames } from "./labels";
  import type {
    WikiProfileResult,
    WikiSectionContent,
    WikiSectionEntry,
    WikiTypeEntry,
  } from "./sample";

  interface Props {
    result: WikiProfileResult;
    error?: unknown;
    types: readonly WikiTypeEntry[];
    sections: readonly WikiSectionEntry[];
    situation: ViewState;
    // Địa chỉ trang hồ sơ, cho liên kết tới hồ sơ khác. Khung bên đưa `onopenprofile` thay vào, để bấm không đổi trang.
    profileHref: (id: string) => string;
    onopenprofile?: (id: string, title: string) => void;
    onback: () => void;
    // Có thì hiện «Soạn», mở trang Wiki.
    oncompose?: () => void;
    // Ở khung bên của Soạn thảo: không có «Quay lại», tiêu đề xuống một bậc vì trang đã có tên bài.
    beside?: boolean;
    // Nhóm Tình trạng nói «tại mốc»: Truyện đã bật Dữ kiện theo mốc.
    timed?: boolean;
    // Lệnh trong «⋯»; bỏ trống thì là `edit`, `rename`, `merge`, `archive` của bản mẫu.
    items?: readonly MenuItem[];
    // Nơi đang dùng và nguồn của bản sao, nằm dưới đầu hồ sơ.
    scope?: Snippet;
    // Wiki tắt ở đâu: lệnh ghi mờ, hồ sơ vẫn đọc được (phiếu P-F62).
    off?: ToolOff;
    // Hàng Tag dưới tên và loại.
    tags?: Snippet;
    // Hồ sơ vừa mở nhận focus vào tiêu đề khi focus không ở phần tử nào.
    focusTitle?: boolean;
    // Địa chỉ trang soạn; bỏ trống thì không có nút «Soạn» (phiếu P-E31).
    editHref?: string;
    oncommand?: (command: string) => void;
    onadd?: (group: WikiGroupCode) => void;
    // Dòng của kho thật nằm giữa tên hồ sơ và các nhóm (phiếu P-E30).
    lines?: Snippet;
    // Dòng «Tên theo ngôn ngữ» ở cuối phần Tổng quan (phiếu P-F76).
    languages?: Snippet;
    onretry: () => void;
    // Dòng ngay dưới tên hồ sơ.
    lead?: Snippet;
  }

  let {
    result,
    error,
    types,
    sections,
    situation,
    profileHref,
    onopenprofile,
    onback,
    oncompose,
    beside = false,
    timed = false,
    items,
    scope,
    off,
    tags,
    focusTitle = false,
    editHref,
    oncommand,
    onadd,
    lines,
    languages,
    onretry,
    lead,
  }: Props = $props();

  let root = $state<HTMLDivElement>();
  let heading = $state<HTMLHeadingElement>();
  $effect(() => {
    if (!heading || !focusTitle) return;
    // Vỏ đặt focus rơi vào vùng cuộn chứa trang này.
    const { activeElement } = heading.ownerDocument;
    if (activeElement === null || activeElement.contains(heading))
      heading.focus({ preventScroll: true });
  });
  export function focusHeading(): void {
    heading?.focus({ preventScroll: true });
  }

  const uid = $props.id();
  const readOnly = $derived(situation === "read_only");
  const openQuotes = new SvelteSet<string>();

  const commands = $derived<readonly MenuItem[]>(
    items ??
      ["edit", "rename", "merge", "archive"].map((id) => ({
        id,
        label: t(`wiki_browse.command.${id}`),
        disabled: readOnly,
      })),
  );

  interface ShownSection extends WikiSectionContent {
    name: string;
  }

  const groups = $derived.by(() => {
    if (result.kind !== "profile") return [];
    const { row, contents } = result;
    const overview: WikiSectionContent = {
      section_code: "overview",
      text: row.summary,
      fields: [
        ...(row.other_names.length > 0
          ? [
              {
                name: t("wiki_browse.profile.other_names"),
                value: row.other_names.map(otherNameText).join(", "),
              },
            ]
          : []),
        {
          name: t("wiki_browse.profile.source"),
          value: sourceText(row.source),
        },
      ],
    };
    return applicableGroups(sections, row.types).map((group) => ({
      code: group.code,
      name: t(
        group.code === "status" && timed
          ? "wiki_browse.group.status_timed"
          : `wiki_browse.group.${group.code}`,
      ),
      shown: group.sections.flatMap(
        ({ section_code, name }): ShownSection[] => {
          const content = contents.find(
            (item) => item.section_code === section_code,
          );
          if (section_code === "overview")
            return [
              {
                ...overview,
                name,
                fields: [
                  ...(overview.fields ?? []),
                  ...(content?.fields ?? []),
                ],
              },
            ];
          return content ? [{ ...content, name }] : [];
        },
      ),
    }));
  });
  const filled = $derived(groups.filter(({ shown }) => shown.length > 0));
  // Quan hệ chưa có lệnh sửa ở màn này nên nhóm trống không được mời thêm.
  const empty = $derived(
    groups.filter(
      ({ code, shown }) => shown.length === 0 && code !== "relations",
    ),
  );

  function toggleQuote(code: string) {
    if (!openQuotes.delete(code)) openQuotes.add(code);
  }

  // Vỏ không đổi chỗ cuộn khi đổi màn: mở từ hàng cuối danh sách thì hồ sơ vẫn phải bắt đầu từ đầu trang. Ở khung bên
  // thì chỉ thân khung cuộn.
  onMount(
    () =>
      root &&
      (root.closest("[data-frame-body]") ?? pageScroller(root)).scrollTo({
        top: 0,
      }),
  );
</script>

{#snippet link(id: string, title: string, label: string, look: string)}
  {#if onopenprofile}
    <button class={look} type="button" onclick={() => onopenprofile(id, title)}>
      {label}
    </button>
  {:else}
    <a class={look} href={profileHref(id)}>{label}</a>
  {/if}
{/snippet}

{#snippet offNotice(place: ToolOff)}
  <ToolOffNotice off={place} note={t("shell.tool_off.wiki_kept")} />
{/snippet}

<div class="profile" class:beside bind:this={root}>
  {#if !beside}
    <div class="lead">
      <button class="back" type="button" onclick={onback}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M19 12H5M11 6l-6 6 6 6" />
        </svg>
        {t("wiki_browse.profile.back")}
      </button>
      <ViewStateNotice state={situation} {onretry} />
    </div>
  {/if}
  {#if error}<ErrorState {error} {onretry} />
  {:else if situation === "loading"}
    <LoadingState label={t("wiki_browse.loading")} />
  {:else if situation === "off"}
    {@render offNotice(off ?? { module: "m02_wiki", story: null })}
  {:else if result.kind === "not_found"}
    <EmptyState
      title={t("wiki_browse.not_found.title")}
      description={t("wiki_browse.not_found.description")}
    />
  {:else if result.kind === "merged"}
    {@const { title, into } = result}
    {#snippet openKept()}
      {@render link(
        into.id,
        into.title,
        t("wiki_browse.merged.open", { name: into.title }),
        "open-kept",
      )}
    {/snippet}
    <EmptyState
      title={t("wiki_browse.merged.title", { name: into.title })}
      description={title
        ? t("wiki_browse.merged.description", { name: title })
        : undefined}
      actions={openKept}
    />
  {:else}
    <header class="bar">
      <svelte:element
        this={beside ? "h2" : "h1"}
        class="title"
        bind:this={heading}
        tabindex="-1"
      >
        {result.row.title}
      </svelte:element>
      <span class="types">{typeNames(types, result.row.types)}</span>
      {#if oncompose}
        <button class="compose" type="button" onclick={oncompose}>
          {t("wiki_browse.profile.compose")}
        </button>
      {:else if editHref}
        <a class="edit" href={editHref}>
          {t("wiki_browse.profile.compose")}
        </a>
      {/if}
      {#if oncommand}<MenuButton
          items={commands}
          label={t("wiki_browse.command.label")}
          onselect={oncommand}
        >
          <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M6 12h.01M12 12h.01M18 12h.01" />
          </svg>
        </MenuButton>{/if}
    </header>
    {@render lead?.()}
    {@render tags?.()}
    {#if off}{@render offNotice(off)}{/if}
    {#if result.archived}<p>{t("wiki_browse.archived")}</p>{/if}
    {@render lines?.()}
    {@render scope?.()}
    {#each filled as group (group.code)}
      <section class="card" aria-labelledby={`${uid}-${group.code}`}>
        <svelte:element
          this={beside ? "h3" : "h2"}
          class="group"
          id={`${uid}-${group.code}`}
        >
          {group.name}
        </svelte:element>
        {#each group.shown as section (section.section_code)}
          {#if section.name !== group.name}
            <svelte:element this={beside ? "h4" : "h3"} class="section">
              {section.name}
            </svelte:element>
          {/if}
          {#if section.text}<p>{section.text}</p>{/if}
          {#if section.fields}
            <dl>
              {#each section.fields as field (field)}
                <div class="field">
                  <dt>{field.name}</dt>
                  <dd>
                    {#if field.targets}
                      {#each field.targets as target (target)}
                        <div>
                          {#if target.purged || !target.title?.trim()}<span>
                              {t("wiki_browse.deleted")}
                            </span>
                          {:else}{@render link(
                              target.id,
                              target.title,
                              target.title,
                              "target",
                            )}
                            {#if target.archived}<span>
                                {t("wiki_browse.archived")}
                              </span>{/if}{/if}
                        </div>
                      {/each}
                    {:else}{field.value}{/if}
                  </dd>
                </div>
              {/each}
            </dl>
          {/if}
          {#if section.section_code === "overview"}{@render languages?.()}{/if}
          {#if section.quote}
            {@const { quote, section_code: code } = section}
            {@const open = openQuotes.has(code)}
            <button
              class="disclosure"
              type="button"
              aria-expanded={open}
              onclick={() => toggleQuote(code)}
            >
              <svg class:open viewBox="0 0 12 12" aria-hidden="true">
                <path d="M4.5 3 7.5 6 4.5 9" />
              </svg>
              {t("wiki_browse.profile.quote", { name: quote.profile_title })}
            </button>
            {#if open}
              <blockquote>
                <p>{quote.text}</p>
                <cite>
                  {t("wiki_browse.profile.quote_source", {
                    name: quote.profile_title,
                    section: quote.section_name,
                  })}
                </cite>
              </blockquote>
            {/if}
          {/if}
        {/each}
      </section>
    {/each}
    {#if onadd && empty.length > 0}
      <div
        class="add"
        role="group"
        aria-label={t("wiki_browse.profile.add_label")}
      >
        <span aria-hidden="true">{t("wiki_browse.profile.add_prefix")}</span>
        {#each empty as { code, name } (code)}
          <button
            type="button"
            disabled={readOnly}
            onclick={() => {
              if (code !== "other") onadd?.(code);
            }}
          >
            {t("wiki_browse.profile.add", { group: name })}
          </button>
        {/each}
      </div>
    {/if}
  {/if}
</div>

<style>
  .profile {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    box-sizing: border-box;
    max-inline-size: var(--content-max-width);
    padding: var(--space-5) var(--space-6) var(--space-7);
  }

  .lead {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .dots {
    stroke-width: 3;
  }

  button {
    font-family: inherit;
    cursor: pointer;
  }

  .back,
  .disclosure {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: var(--space-2);
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .back:focus-visible,
  .target:focus-visible,
  .compose:focus-visible,
  .disclosure:focus-visible,
  .open-kept:focus-visible,
  .edit:focus-visible,
  .add button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .bar {
    position: sticky;
    inset-block-start: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .title {
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-body);
  }

  /* Tiêu đề nhận focus để trình đọc màn hình bắt đầu từ đây, không phải chỗ bấm. */
  .title:focus {
    outline: none;
  }

  .types {
    flex: 1;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .card {
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    overflow-wrap: anywhere;
  }

  .group {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: 0.04em;
    line-height: var(--line-height-label);
    text-transform: uppercase;
  }

  .section {
    margin: var(--space-2) 0 0;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  p,
  dl,
  dd,
  blockquote {
    margin: 0;
  }

  .card > p {
    padding-block: var(--space-1);
  }

  .field {
    display: grid;
    grid-template-columns: calc(var(--space-8) * 3) minmax(0, 1fr);
    gap: var(--space-3);
    padding-block: var(--space-1);
  }

  .field + .field {
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .target {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    text-align: start;
    text-decoration: underline;
    overflow-wrap: anywhere;
  }

  dt {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .disclosure {
    gap: var(--space-1);
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }

  .disclosure svg {
    inline-size: var(--space-3);
    block-size: var(--space-3);
  }

  .disclosure svg.open {
    transform: rotate(90deg);
  }

  blockquote {
    margin-block-start: var(--space-1);
    padding: var(--space-2) var(--space-3);
    border-inline-start: calc(3 * var(--border-width)) solid var(--color-accent);
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  cite {
    color: var(--color-text-muted);
    font-style: normal;
  }

  .add {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-control);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .add button {
    min-block-size: var(--space-5);
    padding: 0 var(--space-2);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-text);
    font-size: var(--font-size-label);
  }

  .add button:disabled {
    cursor: default;
    opacity: 0.55;
  }

  .compose,
  .edit {
    display: inline-flex;
    flex: none;
    align-items: center;
    box-sizing: border-box;
    min-block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-size: var(--font-size-secondary);
    text-decoration: none;
  }

  .compose:hover,
  .edit:hover {
    background: var(--color-selected);
  }

  /* Khung bên hẹp bằng một phần cửa sổ: bớt lề và cột tên trường. */
  .beside {
    padding: var(--space-3);
  }

  .beside .field {
    grid-template-columns: calc(var(--space-8) * 1.5) minmax(0, 1fr);
  }

  .open-kept {
    border: 0;
    display: inline-flex;
    align-items: center;
    min-block-size: var(--control-height);
    padding-inline: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-accent);
    color: var(--color-on-accent);
    font-weight: var(--font-weight-strong);
    text-decoration: none;
  }
</style>
