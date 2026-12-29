<!-- Danh sách quan hệ của một hồ sơ (phiếu P-E37; A18 `.rq-rl`): mỗi dòng có tên quan hệ, đầu kia và khoảng. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { sentence, spansText, typeName } from "./labels";
  import type {
    ProfileItem,
    Relation,
    RelationBoard,
    RelationRow,
  } from "./relations";

  interface Props {
    board: RelationBoard;
    profile: ProfileItem;
    rows: readonly RelationRow[];
    writable: boolean;
    profileHref: (id: string) => string;
    onedit: (relation: Relation) => void;
    onremove: (relation: Relation) => void;
  }

  let { board, profile, rows, writable, profileHref, onedit, onremove }: Props =
    $props();
</script>

{#snippet link(row: RelationRow)}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
  <a href={profileHref(row.other.profile_id)}>{row.other.title}</a>
{/snippet}

<ul aria-label={t("relations.list.label", { profile: profile.title })}>
  {#each rows as row (row.relation.relation_id)}
    <li data-relation={row.relation.relation_id}>
      <p class="text">
        {#if row.incoming}
          {@render link(row)} {row.label} {profile.title}
        {:else}
          {row.label} {@render link(row)}
        {/if}
        <span class="kind">{typeName(row.other.type_code)}</span>
        {#if row.relation.variant}
          <span class="badge">{row.relation.variant}</span>
        {/if}
        {#if row.presence === "uncertain"}
          <span class="badge" data-uncertain>
            {t("relations.list.uncertain")}
          </span>
        {/if}
      </p>
      <p class="span" data-span>{spansText(board, row.relation.spans)}</p>
      <div class="actions">
        <Button
          label={t("relations.list.edit", {
            relation: sentence(board, row.relation),
          })}
          iconOnly
          disabled={!writable}
          onclick={() => onedit(row.relation)}
        >
          {#snippet icon()}
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M4 20h4L19 9l-4-4L4 16z" />
            </svg>
          {/snippet}
        </Button>
        <Button
          label={t("relations.list.remove", {
            relation: sentence(board, row.relation),
          })}
          iconOnly
          disabled={!writable}
          onclick={() => onremove(row.relation)}
        >
          {#snippet icon()}
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 6l12 12M18 6L6 18" />
            </svg>
          {/snippet}
        </Button>
      </div>
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: var(--space-3);
    align-items: center;
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
    /* Danh sách dài chỉ vẽ phần đang thấy. */
    content-visibility: auto;
    contain-intrinsic-block-size: auto var(--space-7);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  a {
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
    text-underline-offset: var(--space-1);
  }

  a:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .kind,
  .span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .kind {
    margin-inline-start: var(--space-1);
  }

  .span {
    grid-row: 2;
  }

  .badge {
    padding-inline: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    color: var(--color-text-soft);
    font-size: var(--font-size-label);
  }

  .actions {
    display: flex;
    grid-row: 1 / span 2;
    grid-column: 2;
    gap: var(--space-1);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
  }
</style>
