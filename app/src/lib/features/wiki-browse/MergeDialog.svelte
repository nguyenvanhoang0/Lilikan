<!-- Hộp «Gộp với hồ sơ khác» trên kho thật (phiếu P-E30; A20 mục 2, F7 mục 3), chuyển từ `wiki-usage/MergeDialog.svelte`.
     Mọi số đến từ `wiki_merge_preview`; hộp không tự đếm và không gộp khi chưa thấy số. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
  import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
  import { errorText, rowOf, typesOf } from "./live";
  import { sourceText, typeNames } from "./labels";
  import {
    isOutdated,
    movesText,
    useGroups,
    type MergeLook,
    type ProfileMerger,
  } from "./merge";
  import NoticeBand from "./NoticeBand.svelte";
  import PlaceGroups from "./PlaceGroups.svelte";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { Announce } from "./profile-writer";

  interface Props {
    profile: WikiProfileGetRes;
    merger: ProfileMerger;
    // Gộp xong, hộp đã đóng: hồ sơ đang mở không còn là bên giữ lại.
    onmovedto: (keptId: string) => void;
    onclosed: (unsure: boolean) => void;
  }

  let { profile, merger, onmovedto, onclosed }: Props = $props();

  const opened = untrack(() => profile);
  const target = untrack(() => merger);
  const commands = appCommands();
  const ops = new PendingOp();
  const uid = $props.id();
  const FEATURES = ["wiki.rel", "wiki.stat", "wiki.prop", "wiki.time"];

  let box: { focusCancel(): void; clearError(): void };
  let candidates = $state.raw<readonly WikiProfileListItem[]>();
  let chosen = $state("");
  let look = $state.raw<MergeLook>();
  let looking = $state(false);
  // Lỗi của lượt đọc gần nhất, kèm cách đọc lại.
  let failure = $state.raw<{ error: unknown; again: () => void }>();
  // Lõi báo hai hồ sơ đã đổi so với bản đang xem.
  let outdated = $state(false);
  let asked = $state(false);
  let mounted = true;
  // Chỉ lượt xem trước mới nhất được vẽ.
  let turn = 0;

  const catalog = typesOf(opened.types);
  const options = $derived(
    (candidates ?? []).map((item) => ({
      value: item.id,
      label: item.title,
      description: [
        typeNames(catalog, item.types),
        sourceText(rowOf(item).source),
      ]
        .filter((part) => part !== "")
        .join(" · "),
    })),
  );
  const moves = $derived(look ? movesText(look.preview.counts) : "");
  const offNames = $derived(
    (look?.preview.off_features ?? [])
      .filter((key) => FEATURES.includes(key))
      .map((key) => t(`wiki_browse.merge.feature.${key}`))
      .join(", "),
  );
  const ready = $derived(
    look !== undefined &&
      !looking &&
      !failure &&
      !outdated &&
      look.preview.block_reason === null,
  );

  async function load(): Promise<void> {
    failure = undefined;
    const found: WikiProfileListItem[] = [];
    let after: string | undefined;
    try {
      do {
        const page = await commands.wikiProfileList({
          scope_id: opened.scope_id,
          limit: 500,
          ...(after === undefined ? {} : { after }),
        });
        if (!mounted) return;
        found.push(...page.items);
        after = page.next;
      } while (after);
      const order = new Intl.Collator("vi");
      candidates = found
        .filter(({ id }) => id !== opened.id)
        .sort((a, b) => order.compare(a.title, b.title));
    } catch (error) {
      if (mounted) failure = { error, again: () => void load() };
    }
  }

  // `read` trả bản xem trước theo chiều gộp mà nơi gọi muốn.
  async function show(read: () => Promise<MergeLook>): Promise<void> {
    const mine = ++turn;
    failure = undefined;
    outdated = false;
    asked = false;
    looking = true;
    box.clearError();
    try {
      const next = await read();
      if (mine === turn) look = next;
    } catch (error) {
      if (mine === turn) failure = { error, again: () => void show(read) };
    } finally {
      if (mine === turn) looking = false;
    }
  }

  function choose(id: string): void {
    const other = candidates?.find((item) => item.id === id);
    if (!other) return;
    look = undefined;
    void show(() => target.suggest(opened, other));
  }

  function again({ source, kept }: MergeLook, swap = false): void {
    void show(() =>
      swap ? target.look(kept, source) : target.look(source, kept),
    );
  }

  async function submit(): Promise<Announce | false> {
    if (!look || !ready) return false;
    const { unrelated, no_shared_word } = look.preview;
    if (unrelated && no_shared_word && !asked) {
      asked = true;
      box.focusCancel();
      return false;
    }
    const { source, kept } = look;
    try {
      const announce = await target.merge(ops, look);
      return () => {
        if (mounted && source.id === opened.id) onmovedto(kept.id);
        announce();
      };
    } catch (error) {
      // Đã rời trang thì không còn chỗ để xem trước lại: để khung hộp báo lỗi.
      if (!mounted || !isOutdated(error)) throw error;
      outdated = true;
      return false;
    }
  }

  const intoView = (node: HTMLElement) =>
    node.scrollIntoView({ block: "nearest" });

  onMount(() => {
    void load();
    return () => (mounted = false);
  });
</script>

<ProfileDialog
  bind:this={box}
  title={t("wiki_browse.merge.title")}
  size="preview"
  primary={look
    ? t("wiki_browse.merge.submit_into", { kept: look.kept.title })
    : t("wiki_browse.merge.submit")}
  close={t("wiki_browse.dialog.cancel")}
  disabled={!ready}
  leftMessage={look && t("wiki_browse.merge.left", { name: look.source.title })}
  onsubmit={submit}
  onclosed={(unsure: boolean) => onclosed(unsure || ops.unsure)}
>
  {#if candidates?.length === 0}
    <p>{t("wiki_browse.merge.alone")}</p>
  {:else if candidates}
    <Dropdown
      label={t("wiki_browse.merge.pick", { name: opened.title })}
      {options}
      bind:value={chosen}
      onchange={choose}
    />
  {:else if !failure}
    <p role="status">{t("wiki_browse.loading")}</p>
  {/if}
  {#if look}
    {@const { source, kept, preview, hidden } = look}
    <div class="sides">
      <p>
        {t("wiki_browse.merge.sides", {
          kept: kept.title,
          name: source.title,
        })}
      </p>
      <Button
        label={t("wiki_browse.merge.swap")}
        disabled={looking}
        onclick={() => again({ source, kept, preview, hidden }, true)}
      />
    </div>
  {/if}
  {#if looking}
    <p role="status">{t("wiki_browse.merge.checking")}</p>
  {:else if look && !failure}
    {@const { source, kept, preview, hidden } = look}
    {@const { counts, block_reason, fields_left } = preview}
    {#if block_reason}
      <NoticeBand
        tone="warn"
        message={t(`wiki_browse.merge.block.${block_reason}`, {
          name: source.title,
        })}
      />
    {/if}
    <div class="moves">
      <p>
        {moves
          ? t("wiki_browse.merge.moves", { moves })
          : t("wiki_browse.merge.unused", { name: source.title })}
      </p>
      {#if counts.self_relations > 0}
        <p>
          {t("wiki_browse.merge.self", { count: counts.self_relations })}
        </p>
      {/if}
      {#if fields_left > 0}
        <p>{t("wiki_browse.merge.fields_left", { count: fields_left })}</p>
      {/if}
      {#if hidden.length > 0}
        <p>
          {t("wiki_browse.merge.hidden", {
            count: counts.bodies_into_hidden,
            names: hidden
              .map(({ name }) => t("wiki_browse.merge.quoted", { name }))
              .join(", "),
          })}
        </p>
      {:else if counts.bodies_into_hidden > 0}
        <p>
          {t("wiki_browse.merge.hidden_unnamed", {
            count: counts.bodies_into_hidden,
          })}
        </p>
      {/if}
      {#if offNames}
        <p>{t("wiki_browse.merge.off", { names: offNames })}</p>
      {/if}
    </div>
    <section aria-labelledby={uid}>
      <h3 id={uid}>
        {t("wiki_browse.merge.used_at", { name: source.title })}
      </h3>
      <PlaceGroups groups={useGroups({ source, kept, preview, hidden })} />
    </section>
  {/if}
  {#if failure}
    {@const { error, again: retry } = failure}
    {#snippet actions()}
      <Button label={t("wiki_browse.retry")} onclick={retry} />
    {/snippet}
    <div {@attach intoView}>
      <NoticeBand tone="error" message={errorText(error)} {actions} />
    </div>
  {:else if outdated && look}
    {@const seen = look}
    {#snippet actions()}
      <Button
        label={t("wiki_browse.merge.review_again")}
        onclick={() => again(seen)}
      />
    {/snippet}
    <div {@attach intoView}>
      <NoticeBand
        tone="error"
        message={t("wiki_browse.merge.outdated")}
        {actions}
      />
    </div>
  {:else if asked && look}
    <div {@attach intoView}>
      <NoticeBand
        tone="error"
        message={t("wiki_browse.merge.ask_again", {
          name: look.source.title,
          kept: look.kept.title,
        })}
      />
    </div>
  {/if}
</ProfileDialog>

<style>
  .sides {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-3);
  }

  .sides p {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 3);
    overflow-wrap: anywhere;
  }

  .moves {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    overflow-wrap: anywhere;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  h3 {
    margin: 0;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
    overflow-wrap: anywhere;
  }
</style>
