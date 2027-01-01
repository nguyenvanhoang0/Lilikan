<!-- Cây kỹ năng của một người học (phiếu P-E64; A18 §5, mức Cơ bản): trạng thái ở mốc, «Mọi lúc» là các lần học và mất. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { boundName } from "./labels";
  import LayeredTree from "./LayeredTree.svelte";
  import { ALWAYS, type ProfileItem, type RelationBoard } from "./relations";
  import { skillLayout, skillMark, skillsAt } from "./skills";
  import TreePanel from "./TreePanel.svelte";

  interface Props {
    board: RelationBoard;
    profile: ProfileItem;
    // Giá trị của ô «Mốc», đúng tới cảnh.
    moment: string;
  }

  let { board, profile, moment }: Props = $props();

  let chosen = $state("");
  let selected = $state<string | null>(null);

  const trees = $derived(board.skills.trees);
  const tree = $derived(
    trees.find(({ tree_id }) => tree_id === chosen) ?? trees[0],
  );
  const layout = $derived(tree && skillLayout(tree));
  const names = $derived(
    new Map(tree?.nodes.map(({ node_id, name }) => [node_id, name])),
  );
  const states = $derived(skillsAt(board.skills, profile.profile_id, moment));
  const nodes = $derived(
    (tree?.nodes ?? []).map(({ node_id, name }) => ({
      id: node_id,
      title: name,
      ...describe(node_id),
    })),
  );
  const shown = $derived(
    nodes.some(({ id }) => id === selected)
      ? nodes.filter(({ id }) => id === selected)
      : nodes,
  );
  const edges = $derived(
    new Map(
      layout?.links.map(({ id }) => [
        id,
        { text: t("relations.skills.needs"), mark: "need" },
      ]),
    ),
  );

  function describe(nodeId: string): { note: string; mark: string } {
    if (moment === ALWAYS) {
      const events = board.skills.history.filter(
        ({ node_id, learner_id }) =>
          node_id === nodeId && learner_id === profile.profile_id,
      );
      const note = events
        .map(({ lost, from }) =>
          t(lost ? "relations.skills.dropped" : "relations.skills.took", {
            start: boundName(board, from),
          }),
        )
        .join(", ");
      return {
        note: note || t("relations.skills.never"),
        mark: note ? "learned" : "plain",
      };
    }
    const skill = states.get(nodeId);
    if (!skill) return { note: t("relations.skills.never"), mark: "plain" };
    const mark = skillMark(skill);
    const missing = skill.missing.map((id) => names.get(id) ?? "").join(", ");
    return { note: t(`relations.skills.${mark}`, { missing }), mark };
  }
</script>

{#if !tree || !layout}
  <EmptyState title={t("relations.skills.empty")} />
{:else}
  {#if trees.length > 1}
    <Dropdown
      label={t("relations.skills.tree")}
      options={trees.map(({ tree_id, name }) => ({
        value: tree_id,
        label: name,
      }))}
      value={tree.tree_id}
      onchange={(value: string) => (chosen = value)}
    />
  {/if}
  <TreePanel
    label={t("relations.skills.panel")}
    title={t("relations.skills.list", { profile: profile.title })}
  >
    {#snippet diagram()}
      <LayeredTree
        label={t("relations.skills.label", {
          tree: tree.name,
          profile: profile.title,
        })}
        head={t("relations.skills.head", {
          tree: tree.name,
          count: nodes.length,
        })}
        {layout}
        {nodes}
        {edges}
        focusId={nodes[0]?.id ?? ""}
        {selected}
        onselect={(id: string | null) => (selected = id)}
      />
    {/snippet}
    <ul>
      {#each shown as { id, title, note, mark } (id)}
        <li data-skill={title} data-mark={mark}>
          <b>{title}</b>
          <span class="muted">{note}</span>
        </li>
      {/each}
    </ul>
  </TreePanel>
{/if}

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .muted {
    color: var(--color-text-muted);
  }
</style>
