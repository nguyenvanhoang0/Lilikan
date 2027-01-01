<!-- Danh sách và trang đọc của một cặp ngôn ngữ (phiếu P-F76, A28 mục 1): bốn nhóm Đề xuất, Đã duyệt, Từ chối, Chưa có
     tên đích ở bên trái; mục đang chọn và lệnh của nó ở bên phải. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import type { TrTermMissingListRes } from "../../types/gen/TrTermMissingListRes";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import type { TrTermRow } from "../../types/gen/TrTermRow";
  import type { TrTermStatus } from "../../types/gen/TrTermStatus";
  import Button from "../../ui/basic/Button.svelte";
  import {
    neighbour,
    type ListGroup,
    type ListRow,
  } from "../../ui/list-reader/layout";
  import ListReader from "../../ui/list-reader/ListReader.svelte";
  import { viewMemory } from "../../ui/list-reader/view-memory";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { longPair, shortLanguage, shortPair, statusName } from "./labels";
  import ProfileChip from "./ProfileChip.svelte";
  import {
    differingWikiName,
    TERM_STATUSES,
    type PickedProfile,
  } from "./terms";

  interface Props {
    // Khóa của phần nhớ trong phiên, xem `listView`.
    view: string;
    pair: TrTermPair;
    terms: readonly TrTermRow[];
    // Trống khi Wiki tắt hoặc chưa đọc xong.
    missing: TrTermMissingListRes | undefined;
    wikiOff: boolean;
    writable: boolean;
    onstatus: (row: TrTermRow, status: TrTermStatus) => void;
    onedit: (row: TrTermRow, pickProfile: boolean) => void;
    onunlink: (row: TrTermRow) => void;
    onadd: (profile: PickedProfile | null) => void;
    onopenprofile?: (profileId: string) => void;
  }

  let {
    view,
    pair,
    terms,
    missing,
    wikiOff,
    writable,
    onstatus,
    onedit,
    onunlink,
    onadd,
    onopenprofile,
  }: Props = $props();

  // `.ls-r`: 38 px.
  const ROW_HEIGHT = 38;
  const MISSING = "missing";
  type Group = TrTermStatus | typeof MISSING;
  const GROUPS: readonly Group[] = [...TERM_STATUSES, MISSING];
  // Cột dữ kiện của khung không tự cắt, nên tên Wiki dài được cắt ở đây; trang đọc có đủ tên.
  const FACT_LENGTH = 18;

  interface Entry {
    readonly id: string;
    readonly group: Group;
    // Chữ đã bỏ dấu để tìm; bỏ dấu một lần cho mỗi lượt đọc.
    readonly text: readonly string[];
    readonly term?: TrTermRow;
    readonly profile?: PickedProfile;
  }

  let frame = $state<HTMLDivElement>();
  let selected = $state.raw<readonly string[]>([]);
  // Khung chỉ đọc phần nhớ lúc dựng, nên đưa danh sách tới một mục là ghi phần nhớ rồi dựng lại khung.
  let shownTimes = $state(0);

  const entries = $derived<readonly Entry[]>([
    ...terms.map((term) => ({
      id: term.term_id,
      group: term.status,
      text: [term.source_text, term.target_text, term.note ?? ""].map(foldVi),
      term,
    })),
    ...(missing?.profiles ?? []).map((profile): Entry => ({
      id: `${MISSING}:${profile.profile_id}`,
      group: MISSING,
      text: [foldVi(profile.title)],
      profile,
    })),
  ]);
  const groups = $derived<readonly ListGroup<Entry>[]>(
    GROUPS.map((id) => ({
      id,
      label:
        id === MISSING ? t("translation_terms.missing.group") : statusName(id),
      items: entries.filter(({ group }) => group === id),
    })),
  );

  // Khung gọi hàm này cho từng mục với cùng một chữ: chỉ bỏ dấu chữ đó một lần.
  let lastQuery = "";
  let needle = "";
  function matches({ text }: Entry, query: string): boolean {
    if (query !== lastQuery) {
      lastQuery = query;
      needle = foldVi(query.trim());
    }
    return text.some((part) => part.includes(needle));
  }

  const headingOf = ({ source_text, target_text }: TrTermRow) =>
    t("translation_terms.row.heading", {
      source: source_text,
      target: target_text,
    });

  const titleOf = ({ term, profile }: Entry) =>
    term ? headingOf(term) : (profile?.title ?? "");

  function rowOf(entry: Entry): ListRow {
    const name = titleOf(entry);
    const { term } = entry;
    if (!term || wikiOff) return { name };
    const wikiName = differingWikiName(term);
    const letters = [...(wikiName ?? "")];
    return {
      name,
      ...(wikiName === null
        ? {}
        : {
            fact: t("translation_terms.row.fact", {
              name:
                letters.length > FACT_LENGTH
                  ? `${letters.slice(0, FACT_LENGTH).join("").trimEnd()}…`
                  : wikiName,
            }),
          }),
      ...(term.profile?.archived
        ? {
            dot: {
              kind: "planned",
              label: t("translation_terms.profile.archived", {
                title: term.profile.title,
              }),
            },
          }
        : {}),
    };
  }

  function menuItems(row: TrTermRow): MenuItem[] {
    const items: MenuItem[] = [
      { id: "edit", label: t("translation_terms.row.edit") },
    ];
    if (row.status === "approved")
      items.push({ id: "reject", label: t("translation_terms.row.reject") });
    if (!wikiOff)
      items.push(
        row.profile_id === null
          ? { id: "link", label: t("translation_terms.row.link") }
          : { id: "unlink", label: t("translation_terms.row.unlink") },
      );
    if (!wikiOff && row.profile && onopenprofile)
      items.push({
        id: "open",
        label: t("translation_terms.row.open_profile", {
          name: row.profile.title,
        }),
        separatorBefore: true,
      });
    return items;
  }

  function run(command: string, row: TrTermRow): void {
    if (command === "edit") onedit(row, false);
    else if (command === "link") onedit(row, true);
    else if (command === "unlink") onunlink(row);
    else if (command === "open" && row.profile)
      onopenprofile?.(row.profile.profile_id);
    else if (command === "reject") onstatus(row, "rejected");
  }

  // Duyệt xong thì trang đọc sang mục khác ngay dưới con trỏ: lần bấm thứ hai của một cú bấm đúp không được tính cho
  // mục đó.
  function press(event: MouseEvent, row: TrTermRow, status: TrTermStatus) {
    if (event.detail < 2) onstatus(row, status);
  }

  function openEntry({ term, profile }: Entry): void {
    if (!writable) return;
    if (term) onedit(term, false);
    else if (profile) onadd(profile);
  }

  // Đề xuất kế tiếp đang hiện trong danh sách, hết phía sau thì đề xuất trước đó.
  export function nextPending(termId: string): string | null {
    const query = viewMemory.get(view)?.query ?? "";
    const pending = entries.filter(({ group }) => group === "pending");
    const open = new Set(
      pending
        .filter((entry) => entry.id !== termId && matches(entry, query))
        .map(({ id }) => id),
    );
    return neighbour(
      pending.map(({ id }) => id),
      termId,
      (id) => open.has(id),
    );
  }

  // Chọn một mục và cuộn tới nó, mở nhóm đang gập và bỏ chữ tìm nếu chữ đó che mất mục.
  export async function show(id: string): Promise<void> {
    const entry = entries.find((item) => item.id === id);
    if (!entry) return;
    const kept = viewMemory.get(view);
    const query = kept?.query ?? "";
    viewMemory.set(view, {
      scrollTop: kept?.scrollTop ?? 0,
      reading: kept?.reading ?? false,
      collapsed: (kept?.collapsed ?? []).filter((item) => item !== entry.group),
      query: matches(entry, query) ? query : "",
      selected: [id],
    });
    selected = [id];
    shownTimes += 1;
    await tick();
    const row = frame?.querySelector<HTMLElement>("[data-stop]");
    row?.scrollIntoView({ block: "nearest" });
    const page = frame?.ownerDocument;
    // Chỉ nhận focus khi phần tử giữ focus vừa bị gỡ.
    if (!page || page.activeElement !== page.body) return;
    const target =
      row ?? frame?.querySelector<HTMLElement>("[data-list-reader-page]");
    target?.focus({ preventScroll: true });
  }
</script>

{#snippet plus()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}

{#snippet dots()}
  <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 12h.01M12 12h.01M18 12h.01" />
  </svg>
{/snippet}

<div bind:this={frame}>
  {#key `${view}/${String(shownTimes)}`}
    <ListReader
      {view}
      label={t("translation_terms.list", { pair: longPair(pair) })}
      {groups}
      row={rowOf}
      rowHeight={ROW_HEIGHT}
      bind:selected
      filter={matches}
      onprimary={openEntry}
      title={titleOf}
    >
      {#snippet tools()}
        <Button
          label={t("translation_terms.add")}
          icon={plus}
          disabled={!writable}
          onclick={() => onadd(null)}
        />
      {/snippet}
      {#snippet readerHead({ term, profile }: Entry)}
        {#if term}
          <span class="about">
            {statusName(term.status)} · {shortPair(pair)}
          </span>
          {#if term.status === "pending"}
            <Button
              label={t("translation_terms.row.reject")}
              disabled={!writable}
              onclick={(event: MouseEvent) => press(event, term, "rejected")}
            />
            <Button
              label={t("translation_terms.row.approve")}
              variant="primary"
              disabled={!writable}
              onclick={(event: MouseEvent) => press(event, term, "approved")}
            />
          {:else if term.status === "rejected"}
            <Button
              label={t("translation_terms.row.restore")}
              disabled={!writable}
              onclick={(event: MouseEvent) => press(event, term, "pending")}
            />
          {/if}
          {#if writable}
            <MenuButton
              label={t("translation_terms.row.menu", {
                name: term.source_text,
              })}
              variant="quiet"
              items={menuItems(term)}
              onselect={(command: string) => run(command, term)}
              children={dots}
            />
          {:else}
            <Button
              label={t("translation_terms.row.menu", {
                name: term.source_text,
              })}
              icon={dots}
              iconOnly
              disabled
            />
          {/if}
        {:else if profile}
          <span class="about">
            {t("translation_terms.missing.about", {
              language: shortLanguage(pair.target_lang),
            })}
          </span>
          <Button
            label={t("translation_terms.add")}
            variant="primary"
            disabled={!writable}
            onclick={() => onadd(profile)}
          />
        {/if}
      {/snippet}
      {#snippet reader({ term }: Entry)}
        {#if term}
          {@const wikiName = wikiOff ? null : differingWikiName(term)}
          {#if wikiName !== null}
            <p class="differs">
              {t("translation_terms.row.wiki_name", { name: wikiName })}
            </p>
          {/if}
          <dl>
            {#if !wikiOff}
              <div>
                <dt>{t("translation_terms.column.profile")}</dt>
                <dd>
                  {#if term.profile}
                    <ProfileChip
                      title={term.profile.title}
                      archived={term.profile.archived}
                    />
                  {:else}
                    {t(
                      term.profile_id === null
                        ? "translation_terms.profile.none"
                        : "translation_terms.profile.gone",
                    )}
                  {/if}
                </dd>
              </div>
            {/if}
            <div>
              <dt>{t("translation_terms.column.note")}</dt>
              <dd>{term.note ?? t("translation_terms.row.no_note")}</dd>
            </div>
          </dl>
        {:else if missing && missing.profiles.length < missing.total}
          <p class="foot">
            {t("translation_terms.missing.shown", {
              shown: missing.profiles.length,
              total: missing.total,
            })}
          </p>
        {/if}
        <p class="foot">{t("translation_terms.foot")}</p>
      {/snippet}
    </ListReader>
  {/key}
</div>

<style>
  .about {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }

  .dots {
    stroke-width: 3;
  }

  .differs {
    margin: 0;
    color: var(--color-text-soft);
  }

  /* `.ls-f`: nhãn 130 px, bên phải là nội dung, kẻ giữa các dòng. */
  dl {
    margin: var(--space-4) 0 0;
    border-block-start: var(--border-width) solid var(--color-line);
  }

  dl div {
    display: grid;
    grid-template-columns: calc(var(--space-6) * 4) minmax(0, 1fr);
    gap: var(--space-3);
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  dt {
    color: var(--color-text-muted);
  }

  dd {
    margin: 0;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .foot {
    margin: var(--space-4) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
