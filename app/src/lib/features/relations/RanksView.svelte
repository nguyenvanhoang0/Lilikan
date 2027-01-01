<!-- Thang bậc (phiếu P-E64; A18 §4, mức Cơ bản): bậc của hồ sơ và ai ở bậc nào tại mốc; «Mọi lúc» là lịch sử giữ bậc. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { boundName } from "./labels";
  import { ALWAYS, type ProfileItem, type RelationBoard } from "./relations";

  interface Props {
    board: RelationBoard;
    profile: ProfileItem;
    // Giá trị của ô «Mốc», đúng tới cảnh.
    moment: string;
  }

  let { board, profile, moment }: Props = $props();

  let chosen = $state("");

  const systems = $derived(
    board.ranks.systems.filter(
      ({ applies_to }) => applies_to === profile.type_code,
    ),
  );
  const system = $derived(
    systems.find(({ system_id }) => system_id === chosen) ?? systems[0],
  );
  const always = $derived(moment === ALWAYS);
  const held = $derived(
    (board.ranks.at.get(moment) ?? []).filter(
      ({ system_id }) => system_id === system?.system_id,
    ),
  );
  const history = $derived(
    board.ranks.history.filter(
      ({ system_id }) => system_id === system?.system_id,
    ),
  );
  const own = $derived(
    held.find(({ holder_id }) => holder_id === profile.profile_id),
  );

  const nameOf = (id: string) => board.profiles.get(id)?.title ?? "";
  const rankName = (id: string | null) =>
    system?.ranks.find(({ rank_id }) => rank_id === id)?.name ?? "";
</script>

{#if !system}
  <EmptyState title={t("relations.ranks.empty")} />
{:else}
  {#if systems.length > 1}
    <Dropdown
      label={t("relations.ranks.system")}
      options={systems.map(({ system_id, name }) => ({
        value: system_id,
        label: name,
      }))}
      value={system.system_id}
      onchange={(value: string) => (chosen = value)}
    />
  {/if}
  {#if !always}
    <p data-rank-now>
      {#if !own}
        {t("relations.ranks.none", { profile: profile.title })}
      {:else if own.rank_id === null}
        {t("relations.ranks.left", { profile: profile.title })}
      {:else}
        {t("relations.ranks.now", {
          profile: profile.title,
          rank: rankName(own.rank_id),
        })}
      {/if}
    </p>
  {/if}
  <h2>{t("relations.ranks.ladder", { system: system.name })}</h2>
  <ol class="ladder">
    {#each [...system.ranks].reverse() as { rank_id, name } (rank_id)}
      {@const holders = held.filter((item) => item.rank_id === rank_id)}
      <li
        data-rank={rank_id}
        aria-current={own?.rank_id === rank_id ? "true" : undefined}
      >
        <b>{name}</b>
        {#if !always}
          <span class="muted">
            {holders.map(({ holder_id }) => nameOf(holder_id)).join(", ") ||
              t("relations.ranks.nobody")}
          </span>
        {/if}
      </li>
    {/each}
  </ol>
  {#if always}
    <h2>{t("relations.ranks.history")}</h2>
    {#if history.length === 0}
      <p class="muted">{t("relations.ranks.no_history")}</p>
    {/if}
    <ul>
      {#each history as { holding_id, rank_id, holder_id, from } (holding_id)}
        <li data-holding>
          {t(rank_id ? "relations.ranks.took" : "relations.ranks.gave_up", {
            profile: nameOf(holder_id),
            rank: rankName(rank_id),
            start: boundName(board, from),
          })}
        </li>
      {/each}
    </ul>
  {/if}
{/if}

<style>
  h2,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  h2 {
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  ul,
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .ladder {
    padding-inline-start: var(--space-4);
    border-inline-start: calc(var(--border-width) * 2) solid
      var(--color-control-line);
  }

  .ladder li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  .ladder li[aria-current] {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  .muted {
    color: var(--color-text-muted);
  }
</style>
