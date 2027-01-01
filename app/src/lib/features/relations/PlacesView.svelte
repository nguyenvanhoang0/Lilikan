<!-- Cây nơi chốn và ai ở đó (phiếu P-E64; A18 §6, mức Cơ bản), theo Chương đang xem. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import { spansText } from "./labels";
  import { placeTree, type PlaceLink } from "./places";
  import type { Bound, ProfileItem, RelationBoard } from "./relations";

  interface Props {
    board: RelationBoard;
    profile: ProfileItem;
    moment: Bound | null;
    profileHref: (id: string) => string;
  }

  let { board, profile, moment, profileHref }: Props = $props();

  const places = $derived(placeTree(board, moment));
  const isSelf = (item: ProfileItem) => item.profile_id === profile.profile_id;
  const home = $derived(
    places.filter(({ here }) => here.some((link) => isSelf(link.profile))),
  );

  // «Mọi lúc» gồm nhiều khoảng khác nhau nên không nói ai ở cùng ai.
  const summary = $derived.by((): string[] => {
    if (moment === null || profile.type_code === "place") return [];
    if (home.length === 0)
      return [t("relations.places.nowhere", { profile: profile.title })];
    return home.map(({ profile: place, here }) => {
      const others = here
        .filter((link) => !isSelf(link.profile))
        .map(named)
        .join(", ");
      return t(others ? "relations.places.with" : "relations.places.alone", {
        profile: profile.title,
        place: place.title,
        others,
      });
    });
  });

  function named({ profile: { title }, uncertain }: PlaceLink): string {
    return uncertain
      ? t("relations.map.uncertain", { relation: title })
      : title;
  }
</script>

{#if places.length === 0}
  <EmptyState title={t("relations.places.empty")} />
{:else}
  {#each summary as line (line)}
    <p data-place-now>{line}</p>
  {/each}
  <ul class="tree" aria-label={t("relations.places.tree")}>
    {#each places as { profile: place, depth, inside, here } (place.profile_id)}
      <li
        data-place={place.title}
        aria-current={isSelf(place) ? "true" : undefined}
        style:margin-inline-start="calc(var(--space-5) * {depth})"
      >
        <a href={profileHref(place.profile_id)}>{place.title}</a>
        {#if inside && inside.relation.spans.length > 0}
          <span class="muted">{spansText(board, inside.relation.spans)}</span>
        {/if}
        <ul>
          {#each here as link (link.relation.relation_id)}
            <li data-here>
              <a href={profileHref(link.profile.profile_id)}>{named(link)}</a>
              <span class="muted">{spansText(board, link.relation.spans)}</span>
            </li>
          {:else}
            <li class="muted">{t("relations.places.nobody")}</li>
          {/each}
        </ul>
      </li>
    {/each}
  </ul>
{/if}

<style>
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tree > li {
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
  }

  .tree > li[aria-current] {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  .tree ul {
    gap: var(--space-1);
    margin-block-start: var(--space-1);
    padding-inline-start: var(--space-4);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  a {
    color: var(--color-accent);
  }

  .muted {
    color: var(--color-text-muted);
  }
</style>
