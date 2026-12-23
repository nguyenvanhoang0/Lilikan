<!-- Phần nối chung của hai màn mẫu: đưa danh mục và các hàm sửa của bộ mẫu vào `ProfileEditor`. -->
<script lang="ts">
  import { withViewState, type ViewState } from "../../shell/view-state";
  import type { Naming, WikiProfile } from "./profile";
  import ProfileEditor from "./ProfileEditor.svelte";
  import {
    CITED_IN,
    RELATIONS_FEATURE,
    SAMPLE_ATTRIBUTES,
    SAMPLE_FEATURES,
    SAMPLE_LANGUAGE,
    SAMPLE_SECTIONS,
    SAMPLE_TYPES,
  } from "./sample";
  import {
    editProfile,
    hiddenAttributeIds,
    listedProfiles,
    setAttributeHidden,
    splitItem,
  } from "./sample-store";

  interface Props {
    profile: WikiProfile;
    situation: ViewState;
    naming?: Naming;
  }

  let { profile, situation, naming }: Props = $props();

  const relationsOn = $derived(situation !== "off");
  const sections = $derived(
    SAMPLE_SECTIONS.filter(
      ({ feature }) =>
        !feature ||
        (SAMPLE_FEATURES.includes(feature) &&
          (relationsOn || feature !== RELATIONS_FEATURE)),
    ),
  );
  const attributes = $derived(
    SAMPLE_ATTRIBUTES.filter(
      ({ source }) => relationsOn || source !== "relation",
    ),
  );

  // «Được trích ở» đọc ngược từ trích dẫn của các hồ sơ khác, không lưu.
  const shown = $derived.by(() => {
    const citing = listedProfiles()
      .filter(({ items }) =>
        Object.values(items).some((entries) =>
          entries.some(
            (item) => item.kind === "quote" && item.profile_id === profile.id,
          ),
        ),
      )
      .map(({ title }) => title);
    return {
      ...profile,
      values: { ...profile.values, [CITED_IN]: citing.join(", ") },
    };
  });

  function open(id: string): void {
    const query = withViewState(
      new URLSearchParams({ profile: id }),
      situation,
    );
    globalThis.location.hash = `#/p/wiki-edit?${query}`;
  }
</script>

<ProfileEditor
  profile={shown}
  {naming}
  {situation}
  {sections}
  {attributes}
  types={SAMPLE_TYPES}
  profiles={listedProfiles()}
  hidden={hiddenAttributeIds()}
  lang={SAMPLE_LANGUAGE}
  onedit={editProfile}
  onhide={setAttributeHidden}
  onsplit={splitItem}
  onopen={open}
/>
