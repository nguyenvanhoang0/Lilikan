<!-- Phần nối chung của hai màn mẫu: đưa danh mục và các hàm sửa của bộ mẫu vào `ProfileEditor`. -->
<script lang="ts">
  import {
    viewState,
    withViewState,
    type ViewState,
  } from "../../shell/view-state";
  import type { Naming, TextItem, WikiProfile } from "./profile";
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
    startSection?: string;
    naming?: Naming;
  }

  let { profile, situation, startSection, naming }: Props = $props();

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

  const ROUTE = "#/p/wiki-edit-sample?";

  const hrefOf = (id: string, state: ViewState) =>
    `${ROUTE}${withViewState(new URLSearchParams({ profile: id }), state)}`;

  function open(id: string): void {
    globalThis.location.hash = hrefOf(id, situation);
  }

  // Hoàn tác xóa hồ sơ vừa tách: đang mở chính hồ sơ đó thì về hồ sơ nguồn. Thay địa chỉ chứ không thêm mục lịch
  // sử, để nút Lùi không dẫn lại hồ sơ đã xóa.
  function split(
    sourceId: string,
    sectionCode: string,
    item: TextItem,
    typeCode: string,
  ): () => void {
    const { id, undo } = splitItem(sourceId, sectionCode, item, typeCode);
    return () => {
      undo();
      const { location } = globalThis;
      if (!location.hash.startsWith(ROUTE)) return;
      const params = new URLSearchParams(location.hash.slice(ROUTE.length));
      if (params.get("profile") === id)
        location.replace(hrefOf(sourceId, viewState(params)));
    };
  }
</script>

<ProfileEditor
  profile={shown}
  {naming}
  {situation}
  {startSection}
  {sections}
  {attributes}
  types={SAMPLE_TYPES}
  profiles={listedProfiles()}
  hidden={hiddenAttributeIds()}
  lang={SAMPLE_LANGUAGE}
  onedit={editProfile}
  onhide={setAttributeHidden}
  onsplit={split}
  onopen={open}
/>
