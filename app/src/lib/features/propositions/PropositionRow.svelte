<!-- Một hàng của danh sách mệnh đề (phiếu P-E21; `.mdl-row` của A8). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    personName,
    placeLabel,
    verdictLabel,
    verdictSign,
    verdictTone,
  } from "./labels";
  import {
    READER,
    statusOf,
    summaryOf,
    type Board,
    type PropositionView,
  } from "./propositions";

  interface Props {
    board: Board;
    proposition: PropositionView;
    byChapter: boolean;
    level: 2 | 3;
    groupKey: string;
    onopen: (id: string, key: string, turnId: string | null) => void;
    // Vắng thì không có menu ⋯.
    onarchive?: (id: string) => void;
  }

  let {
    board,
    proposition,
    byChapter,
    level,
    groupKey,
    onopen,
    onarchive,
  }: Props = $props();

  // Quá số này thì gộp thành «và N người khác», để hàng không cao lên theo số người.
  const MAX_PEOPLE = 8;

  const id = $derived(proposition.proposition_id);
  const sceneOf = $derived(
    new Map(board.scenes.map((scene) => [scene.scene_id, scene])),
  );
  const label = (sceneId: string) =>
    placeLabel(sceneOf.get(sceneId) ?? null, byChapter);
  const summary = $derived(summaryOf(proposition));
  const places = $derived([
    ...new Set(
      summary.chapters?.map((chapter) => chapter.label) ??
        summary.places.map(label),
    ),
  ]);
  const track = $derived.by(() => {
    const count = summary.turn_count;
    if (count === 0) return t("propositions.row.no_turns");
    const [first] = places;
    const last = places[places.length - 1];
    return places.length === 1
      ? t("propositions.row.one_place", { count, first })
      : t("propositions.row.places", { count, first, last });
  });
  const people = $derived([...proposition.participants, READER]);
  const wrong = $derived(
    [...summary.verdicts.values()].filter(
      (verdict) => verdictTone({ verdict }) === "bad",
    ).length,
  );
  const conflictPlace = $derived(
    proposition.turns.find(
      ({ turn_id }) => turn_id === proposition.conflict_turn_id,
    )?.scene_id,
  );
  const status = $derived(statusOf(proposition));
  const key = (part: string) => `${groupKey}/${id}/${part}`;
</script>

<li data-proposition={id} data-status={proposition.status}>
  <div class="main">
    <svelte:element this={`h${level}`} class="name">
      <button
        type="button"
        class="question"
        data-return={key("question")}
        onclick={() => onopen(id, key("question"), null)}
      >
        {proposition.question}
      </button>
    </svelte:element>
    <small>
      {t("propositions.row.start", {
        place: label(proposition.start_scene_id),
      })}
    </small>
    <ul class="people">
      {#each people.slice(0, MAX_PEOPLE) as person (person)}
        {@const verdict = summary.verdicts.get(person)}
        <li data-tone={verdict ? verdictTone({ verdict }) : "none"}>
          {#if verdict}
            <span
              class="sign"
              role="img"
              aria-label={verdictLabel({ verdict })}
              title={t("propositions.row.person", {
                name: personName(board, person),
                verdict: verdictLabel({ verdict }),
              })}
            >
              {verdictSign({ verdict })}
            </span>
          {/if}
          {personName(board, person)}
        </li>
      {/each}
      {#if people.length > MAX_PEOPLE}
        <li data-tone="none">
          {t("propositions.row.more_people", {
            count: people.length - MAX_PEOPLE,
          })}
        </li>
      {/if}
    </ul>
    {#if proposition.conflict_turn_id && conflictPlace}
      <button
        type="button"
        class="conflict"
        data-conflict
        data-return={key("conflict")}
        onclick={() =>
          onopen(id, key("conflict"), proposition.conflict_turn_id)}
      >
        {t("propositions.conflict", { place: label(conflictPlace) })}
      </button>
    {/if}
  </div>
  <div class="status">
    <span class="badge" data-badge={status}>
      {t(`propositions.status.${status}`)}
    </span>
    {#if wrong > 0}
      <small>{t("propositions.row.wrong", { count: wrong })}</small>
    {/if}
  </div>
  <div class="track">
    <small>{track}</small>
  </div>
  <button
    type="button"
    class="open"
    aria-label={t("propositions.row.open_name", {
      question: proposition.question,
    })}
    data-return={key("open")}
    onclick={() => onopen(id, key("open"), null)}
  >
    {t("propositions.row.open")}
  </button>
  {#if onarchive}
    <span data-row-menu>
      <MenuButton
        items={[{ id: "archive", label: t("propositions.archive") }]}
        label={t("propositions.row.more", { question: proposition.question })}
        variant="quiet"
        onselect={() => onarchive(id)}
      >
        <span aria-hidden="true">⋯</span>
      </MenuButton>
    </span>
  {/if}
</li>

<style>
  [data-proposition] {
    display: grid;
    grid-template-columns:
      minmax(0, 3fr) minmax(0, 1fr) minmax(0, 1fr)
      auto auto;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  [data-proposition][data-status="closed"] {
    background: var(--color-chrome);
  }

  .main,
  .status,
  .track {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .name {
    max-inline-size: 100%;
    margin: 0;
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  button {
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .question {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
    text-align: start;
    overflow-wrap: anywhere;
  }

  .question:hover {
    color: var(--color-accent);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .people {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .people li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: calc(var(--space-1) / 2) var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-pill);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .sign {
    font-weight: var(--font-weight-strong);
  }

  [data-tone="good"] .sign {
    color: var(--color-accent);
  }

  [data-tone="part"] .sign {
    color: var(--color-warm);
  }

  [data-tone="bad"] .sign {
    color: var(--color-error);
  }

  .conflict {
    min-block-size: var(--space-5);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-error);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    color: var(--color-text);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-label);
    text-align: start;
  }

  .badge {
    padding: calc(var(--space-1) / 2) var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  [data-badge="reopen"] {
    border: var(--border-width) solid var(--color-warm);
  }

  .open {
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-size: var(--font-size-secondary);
  }

  .open:hover {
    background: var(--color-selected);
  }
</style>
