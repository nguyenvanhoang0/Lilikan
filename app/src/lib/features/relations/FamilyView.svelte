<!-- Cây gia đình kèm xưng hô (phiếu P-E64; A18 §3): nút và cạnh theo quan hệ đang có ở Chương đang xem. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { familyTree, type FamilyMember, type Gender } from "./family";
  import { familyEdgeText, kinText, sentence } from "./labels";
  import LayeredTree from "./LayeredTree.svelte";
  import {
    involves,
    type Bound,
    type ProfileItem,
    type RelationBoard,
  } from "./relations";
  import TreePanel from "./TreePanel.svelte";

  interface Props {
    board: RelationBoard;
    profile: ProfileItem;
    moment: Bound | null;
    writable: boolean;
    profileHref: (id: string) => string;
    ongender: (profileId: string, gender: Gender) => void;
  }

  let { board, profile, moment, writable, profileHref, ongender }: Props =
    $props();

  const GENDERS = ["male", "female"] as const;

  let selected = $state<string | null>(null);

  const tree = $derived(familyTree(board, profile.profile_id, moment));
  const picked = $derived(
    tree.members.find((member) => member.profile.profile_id === selected),
  );
  const members = $derived(picked ? [picked] : tree.members);
  const links = $derived(
    tree.edges.filter(
      ({ relation }) =>
        !picked || involves(relation, picked.profile.profile_id),
    ),
  );
  const marks = $derived(
    new Map(
      tree.edges.map((edge) => [
        edge.relation.relation_id,
        {
          text: familyEdgeText(board, edge),
          mark: edge.former
            ? "former"
            : edge.uncertain
              ? "uncertain"
              : edge.relation.variant === edge.type.variants?.[1]
                ? "adopted"
                : "birth",
        },
      ]),
    ),
  );

  const isSelf = ({ profile: { profile_id } }: FamilyMember) =>
    profile_id === profile.profile_id;
  const role = (member: FamilyMember) =>
    isSelf(member) ? t("relations.kin.self") : kinText(member.kin);

  // Đang thiếu gì thì nói đúng điều đó.
  function missing({ kin, profile: { title } }: FamilyMember): string | null {
    return kin?.missing
      ? t(`relations.kin.missing_${kin.missing}`, { profile: title })
      : null;
  }

  function note(member: FamilyMember): string {
    const lack = missing(member);
    return lack ? `${role(member)} (${lack})` : role(member);
  }
</script>

{#if tree.edges.length === 0}
  <EmptyState
    title={t("relations.family_tree.empty", { profile: profile.title })}
  />
{:else}
  <TreePanel
    label={t("relations.family_tree.panel")}
    title={picked?.profile.title ??
      t("relations.family_tree.people", { profile: profile.title })}
  >
    {#snippet diagram()}
      <LayeredTree
        label={t("relations.family_tree.label", { profile: profile.title })}
        head={t("relations.family_tree.head", {
          profile: profile.title,
          count: tree.members.length,
        })}
        layout={tree.layout}
        nodes={tree.members.map((member) => ({
          id: member.profile.profile_id,
          title: member.profile.title,
          note: note(member),
          mark: isSelf(member) ? "self" : "person",
        }))}
        edges={marks}
        focusId={profile.profile_id}
        selected={picked ? selected : null}
        onselect={(id: string | null) => (selected = id)}
      />
    {/snippet}
    <ul>
      {#each members as member (member.profile.profile_id)}
        {@const { profile_id, title } = member.profile}
        <li data-kin={profile_id}>
          <a href={profileHref(profile_id)}>{title}</a>
          <span data-term>{role(member)}</span>
          {#if member.kin?.adopted}
            <span class="muted">{t("relations.kin.adopted")}</span>
          {/if}
          {#if missing(member)}
            <span class="muted" data-missing>{missing(member)}</span>
          {/if}
          {#if member.kin?.gender !== undefined}
            <SegmentedControl
              label={t("relations.gender.label", { profile: title })}
              options={GENDERS.map((value) => ({
                value,
                label: t(`relations.gender.${value}`),
                disabled: !writable,
              }))}
              value={member.kin.gender ?? ""}
              onchange={(value: string) =>
                ongender(profile_id, value === "male" ? "male" : "female")}
            />
          {/if}
        </li>
      {/each}
    </ul>
    <h3>{t("relations.family_tree.links")}</h3>
    <ul>
      {#each links as { relation } (relation.relation_id)}
        <li data-family-edge={relation.relation_id}>
          <span>{sentence(board, relation)}</span>
          <span class="muted">{marks.get(relation.relation_id)?.text}</span>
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
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  h3 {
    margin: var(--space-4) 0 var(--space-2);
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
