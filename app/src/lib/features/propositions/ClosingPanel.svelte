<!-- Khung Điểm kết thúc của một mệnh đề (phiếu P-E50; A8 mục 3): gợi ý tại một chỗ, đóng, mở lại, giữ đóng và chọn chỗ
     khác. App chỉ gợi ý, tác giả mới đóng. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { message } from "../../workspace/idea-writes";
  import {
    closingPlaceLabel,
    personName,
    placeOption,
    placeOptions,
  } from "./labels";
  import {
    CLOSING_KINDS,
    type Board,
    type ClosingKind,
    type ClosingOptions,
    type ClosingPlace,
    type ClosingSuggestion,
    type PropositionView,
  } from "./propositions";

  interface Props {
    board: Board;
    proposition: PropositionView;
    byChapter: boolean;
    writable: boolean;
    // Chỗ xét khi tác giả chưa chọn: cảnh của cột đang xem.
    currentSceneId: string;
    // Trống khi bản mẫu chưa tính trạng thái đó.
    suggest: (
      place: ClosingPlace,
      options: ClosingOptions,
    ) => ClosingSuggestion | null | Promise<ClosingSuggestion | null>;
    onclose: (place: ClosingPlace, kind: ClosingKind) => void;
    onreopen: () => void;
    onkeep: () => void;
  }

  let {
    board,
    proposition,
    byChapter,
    writable,
    currentSceneId,
    suggest,
    onclose,
    onreopen,
    onkeep,
  }: Props = $props();

  const id = $props.id();
  let root = $state<HTMLElement>();
  let picked = $state<string | null>(null);
  let countReader = $state(true);
  let countLucky = $state(true);
  // Đang chọn chỗ đóng khác cho mệnh đề đã mất chỗ đóng.
  let moving = $state(false);

  const closing = $derived(proposition.closing);
  const placed = $derived(
    closing && closing.record !== "unplaced" ? closing.record : null,
  );
  const lost = $derived(closing?.reopen.includes("place_lost") ?? false);
  const choosing = $derived(closing === null || (lost && moving));
  // Không đóng được ở chỗ trước điểm bắt đầu.
  const places = $derived.by(() => {
    const start = board.scenes.find(
      ({ scene_id }) => scene_id === proposition.start_scene_id,
    );
    const from = board.scenes.findIndex((scene) =>
      byChapter ? scene.chapter_no === start?.chapter_no : scene === start,
    );
    return placeOptions(
      board.scenes
        .slice(Math.max(from, 0))
        .filter(({ before_story }) => !before_story),
      byChapter,
      "last",
    );
  });
  const sceneId = $derived(
    placeOption(board.scenes, picked ?? currentSceneId, places) ||
      (places.at(0)?.value ?? ""),
  );
  const place = $derived<ClosingPlace>({
    chapter_no:
      board.scenes.find(({ scene_id }) => scene_id === sceneId)?.chapter_no ??
      0,
    scene_id: byChapter ? null : sceneId,
  });
  let tries = $state(0);
  const asked = $derived.by(() => {
    void tries;
    return choosing && proposition.closable && places.length > 0
      ? suggest(place, { count_reader: countReader, count_lucky: countLucky })
      : null;
  });
  // Gợi ý của lõi đến sau: trong lúc chờ không dùng gợi ý của chỗ trước.
  let answer = $state.raw<{
    readonly of: unknown;
    readonly suggestion: ClosingSuggestion | null;
    readonly error?: string;
  }>();
  $effect(() => {
    const question = asked;
    if (!(question instanceof Promise)) return;
    void question.then(
      (suggestion) => (answer = { of: question, suggestion }),
      (cause: unknown) =>
        (answer = { of: question, suggestion: null, error: message(cause) }),
    );
  });
  const arrived = $derived(
    asked instanceof Promise
      ? answer?.of === asked
        ? answer
        : null
      : { suggestion: asked, error: undefined },
  );
  const suggestion = $derived(arrived?.suggestion ?? null);
  const suggested = $derived(
    suggestion && typeof suggestion === "object" && "close" in suggestion
      ? suggestion.close
      : null,
  );
  const lacking = $derived(
    suggestion && typeof suggestion === "object" && "open" in suggestion
      ? suggestion.open
      : [],
  );
  // Kiểu nên chọn: kiểu cũ nếu chỗ mới vẫn nhận, không thì theo gợi ý.
  const preferred = $derived(
    placed && isAllowed(placed.kind) ? placed.kind : suggested,
  );

  // «Sáng tỏ» và «sáng tỏ một phần» chỉ nhận khi đúng gợi ý.
  function isAllowed(kind: ClosingKind): boolean {
    return kind === "left_open" || kind === "irrelevant" || kind === suggested;
  }

  // Nút vừa bấm biến mất cùng trạng thái cũ, nên đưa focus sang nút thay chỗ nó.
  async function focus(part: "place" | "reopen" | "move"): Promise<void> {
    await tick();
    root?.querySelector<HTMLElement>(`[data-closing-${part}] button`)?.focus();
  }

  function close(kind: ClosingKind): void {
    onclose(place, kind);
    moving = false;
    void focus("reopen");
  }

  function retry(): void {
    tries += 1;
    void focus("place");
  }

  function reopen(): void {
    moving = false;
    onreopen();
    void focus("place");
  }
</script>

<section
  class:dim={!proposition.closable}
  data-closing
  tabindex="-1"
  aria-labelledby={`${id}-title`}
  bind:this={root}
>
  <h2 id={`${id}-title`}>{t("propositions.closing.title")}</h2>
  {#if !proposition.closable}
    <p>{t("propositions.closing.pending")}</p>
  {:else}
    {#if closing}
      {#if closing.reopen.length > 0}
        <div class="notice" role="status" data-reopen-notice>
          {#each closing.reopen as reason (reason)}
            <p>{t(`propositions.closing.reason.${reason}`)}</p>
          {/each}
        </div>
      {/if}
      <p data-closed>
        {#if !placed}
          {t("propositions.closing.unplaced")}
        {:else if lost}
          {t("propositions.closing.closed", {
            kind: t(`propositions.closing.kind.${placed.kind}`),
          })}
        {:else}
          {t("propositions.closing.closed_at", {
            place: closingPlaceLabel(board, placed.place, byChapter),
            kind: t(`propositions.closing.kind.${placed.kind}`),
          })}
        {/if}
      </p>
      {#if closing.still_wrong.length > 0}
        <p data-still-wrong>
          {t("propositions.closing.still_wrong", {
            names: closing.still_wrong
              .map((who) => personName(board, who))
              .join(", "),
          })}
        </p>
      {/if}
      {#if closing.ignored_turns.length > 0}
        <p data-ignored>
          {t("propositions.closing.ignored", {
            count: closing.ignored_turns.length,
          })}
        </p>
      {/if}
      <div class="line">
        <span data-closing-reopen>
          <Button
            label={t("propositions.closing.reopen")}
            variant={closing.reopen.length > 0 && !moving
              ? "primary"
              : "secondary"}
            disabled={!writable}
            onclick={reopen}
          />
        </span>
        {#if lost && !moving}
          <span data-closing-move>
            <Button
              label={t("propositions.closing.move")}
              disabled={!writable}
              onclick={() => {
                moving = true;
                void focus("place");
              }}
            />
          </span>
        {:else if closing.reopen.length > 0 && !lost}
          <Button
            label={t("propositions.closing.keep")}
            disabled={!writable}
            onclick={() => {
              onkeep();
              void focus("reopen");
            }}
          />
        {/if}
      </div>
    {/if}
    {#if choosing && places.length === 0}
      <p data-no-chapter>{t("propositions.closing.no_chapter")}</p>
    {:else if choosing}
      <div class="line">
        <span data-closing-place>
          <Dropdown
            label={t(
              byChapter
                ? "propositions.closing.place_chapter"
                : "propositions.closing.place",
            )}
            options={places}
            value={sceneId}
            onchange={(value: string) => (picked = value)}
          />
        </span>
        <span class="option">
          <span>{t("propositions.closing.reader")}</span>
          <SegmentedControl
            label={t("propositions.closing.reader")}
            options={[
              { value: "yes", label: t("propositions.closing.reader_yes") },
              { value: "no", label: t("propositions.closing.reader_no") },
            ]}
            value={countReader ? "yes" : "no"}
            onchange={(value: string) => (countReader = value === "yes")}
          />
        </span>
        <span class="option">
          <span>{t("propositions.closing.lucky")}</span>
          <SegmentedControl
            label={t("propositions.closing.lucky")}
            options={[
              { value: "yes", label: t("propositions.closing.lucky_yes") },
              { value: "no", label: t("propositions.closing.lucky_no") },
            ]}
            value={countLucky ? "yes" : "no"}
            onchange={(value: string) => (countLucky = value === "yes")}
          />
        </span>
      </div>
      {#if arrived?.error}
        <div class="line" role="alert">
          <p>{t("propositions.closing.failed", { reason: arrived.error })}</p>
          <Button label={t("ui.basic.error_state.retry")} onclick={retry} />
        </div>
      {/if}
      <div role="status" data-suggestion>
        {#if !arrived || arrived.error}
          <!-- Đang chờ lõi, hoặc lỗi đã báo ở trên. -->
        {:else if suggestion === null}
          <p>{t("propositions.closing.pending")}</p>
        {:else if suggestion === "unavailable"}
          <p>{t("propositions.closing.unavailable")}</p>
        {:else if suggested}
          <p>
            <b>{t(`propositions.closing.suggest.${suggested}`)}</b>
          </p>
        {:else}
          <p>{t("propositions.closing.open", { count: lacking.length })}</p>
          <ul>
            {#each lacking as { subject, grade } (subject)}
              <li data-grade={grade}>
                {t("propositions.closing.lacking", {
                  name: personName(board, subject),
                  grade: t(`propositions.closing.grade.${grade}`),
                })}
              </li>
            {/each}
          </ul>
        {/if}
      </div>
      {#if placed}
        <p data-old-kind>
          {t(
            isAllowed(placed.kind)
              ? "propositions.closing.old_kind"
              : "propositions.closing.old_kind_gone",
            { kind: t(`propositions.closing.kind.${placed.kind}`) },
          )}
        </p>
      {/if}
      <div
        class="line"
        role="group"
        aria-label={t("propositions.closing.kinds")}
        aria-describedby={`${id}-hint`}
      >
        {#each CLOSING_KINDS as kind (kind)}
          <Button
            label={t("propositions.closing.close", {
              kind: t(`propositions.closing.kind.${kind}`),
            })}
            variant={kind === preferred ? "primary" : "secondary"}
            disabled={!writable || !isAllowed(kind)}
            onclick={() => close(kind)}
          />
        {/each}
        {#if closing}
          <Button
            label={t("propositions.closing.cancel")}
            onclick={() => {
              moving = false;
              void focus("move");
            }}
          />
        {/if}
      </div>
      <p id={`${id}-hint`}>{t("propositions.closing.hint")}</p>
    {/if}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  section:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  section.dim {
    border-style: dashed;
    color: var(--color-text-muted);
  }

  h2,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  h2 {
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  p,
  li,
  .option {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  .notice {
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-warning);
    border-radius: var(--radius-control);
    background: var(--color-warning-bg);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .option {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    margin-inline-start: var(--space-2);
    color: var(--color-text-muted);
  }

  [data-suggestion] {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    padding: 0 var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-pill);
  }

  li[data-grade="wrong"] {
    border-color: var(--color-error);
    background: var(--color-error-bg);
  }

  p[id] {
    color: var(--color-text-muted);
  }
</style>
