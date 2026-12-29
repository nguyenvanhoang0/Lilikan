import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { KIND } from "../types/gen/codes.ts";

const workspace = JSON.parse(
  readFileSync(new URL("./workspace.json", import.meta.url), "utf8"),
);
const catalog = new URL(
  "../../../../docs/phat-trien/sqlite/danh_muc_ma.toml",
  import.meta.url,
);
const structureDdl = new URL(
  "../../../../docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql",
  import.meta.url,
);
const [story] = workspace.stories;

function checkLinks(data, table, field, targets, key = field) {
  const ids = new Set(targets.map((row) => row[key]));
  for (const row of data[table]) {
    const id = row[field];
    assert.ok(id === null || ids.has(id), `${table}.${field}: missing ${id}`);
  }
}

function checkReferences(data) {
  const scopes = [{ story_id: data.library_id }, ...data.stories];
  const contexts = [{ context_id: data.library_context_id }, ...data.stories];
  for (const [table, fields] of Object.entries({
    docs: { context_id: [contexts] },
    objects: {
      owner_scope_id: [scopes, "story_id"],
      archive_op_id: [data.archive_ops, "op_id"],
    },
    ideas: {
      idea_id: [data.objects, "object_id"],
      body_doc_id: [data.docs, "doc_id"],
    },
    idea_tags: { scope_id: [scopes, "story_id"] },
    idea_tag_links: { idea_id: [data.ideas], tag_id: [data.idea_tags] },
    idea_uses: {
      idea_id: [data.ideas],
      target_id: [data.objects, "object_id"],
      context_id: [contexts],
    },
    wiki_profiles: {
      profile_id: [data.objects, "object_id"],
      body_doc_id: [data.docs, "doc_id"],
      cover_asset_id: [data.asset_items, "asset_id"],
    },
    wiki_profile_types: { profile_id: [data.wiki_profiles] },
    wiki_names: { profile_id: [data.wiki_profiles] },
    wiki_merges: {
      kept_profile_id: [data.wiki_profiles, "profile_id"],
      merged_profile_id: [data.wiki_profiles, "profile_id"],
    },
    wiki_redirects: {
      from_profile_id: [data.wiki_profiles, "profile_id"],
      to_profile_id: [data.wiki_profiles, "profile_id"],
      merge_id: [data.wiki_merges],
    },
    tl_timelines: { context_id: [contexts] },
    tl_scenes: {
      context_id: [contexts],
      scene_id: [data.objects, "object_id"],
      timeline_id: [data.tl_timelines],
      volume_id: [data.volumes],
    },
    tl_arcs: { context_id: [contexts] },
    tl_arc_members: {
      context_id: [contexts],
      arc_id: [data.tl_arcs],
      scene_id: [data.tl_scenes],
      chapter_id: [data.chapters],
    },
    tl_mentions: {
      context_id: [contexts],
      scene_id: [data.tl_scenes],
      subject_id: [data.objects, "object_id"],
    },
    act_sessions: {
      usage_session_id: [data.act_sessions, "session_id"],
      scope_id: [scopes, "story_id"],
      doc_id: [data.docs],
    },
    act_spans: {
      session_id: [data.act_sessions],
      scope_id: [scopes, "story_id"],
      doc_id: [data.docs],
    },
    journey_manual_entries: { scope_id: [scopes, "story_id"] },
    pub_targets: {
      target_id: [data.objects, "object_id"],
      story_id: [data.stories],
    },
    pub_records: {
      context_id: [contexts],
      chapter_id: [data.chapters],
      target_id: [data.pub_targets],
      replaces_publication_id: [data.pub_records, "publication_id"],
    },
    pub_record_revisions: {
      publication_id: [data.pub_records],
      doc_id: [data.docs],
      revision_id: [data.doc_revisions],
    },
    doc_versions: {
      version_id: [data.objects, "object_id"],
      doc_id: [data.docs],
      source_revision_id: [data.doc_revisions, "revision_id"],
    },
    doc_revisions: {
      context_id: [contexts],
      doc_id: [data.docs],
      version_id: [data.doc_versions],
      parent_revision_id: [data.doc_revisions, "revision_id"],
      content_key: [data.content_blobs],
    },
    doc_version_tips: {
      context_id: [contexts],
      doc_id: [data.docs],
      version_id: [data.doc_versions],
      revision_id: [data.doc_revisions],
    },
    chapter_docs: {
      context_id: [contexts],
      chapter_id: [data.chapters],
      doc_id: [data.docs],
    },
    tr_sources: {
      context_id: [contexts],
      translated_doc_id: [data.docs, "doc_id"],
      translated_version_id: [data.doc_versions, "version_id"],
      source_doc_id: [data.docs, "doc_id"],
      source_revision_id: [data.doc_revisions, "revision_id"],
    },
    scope_shared_refs: {
      using_scope_id: [scopes, "story_id"],
      object_id: [data.objects],
    },
    review_queue: { target_id: [data.tl_scenes, "scene_id"] },
  })) {
    for (const [field, [targets, key]] of Object.entries(fields)) {
      checkLinks(data, table, field, targets, key);
    }
  }

  // Kiểm revision của Doc gắn Chương. Bản thảo P-D01 chỉ có mốc đọc mẫu.
  const chapterDocIds = new Set(data.chapter_docs.map(({ doc_id }) => doc_id));
  for (const { doc_id, context_id, rev } of data.docs) {
    if (chapterDocIds.has(doc_id)) {
      assert.ok(
        data.doc_revisions.some(
          (revision) =>
            revision.revision_id === rev &&
            revision.doc_id === doc_id &&
            revision.context_id === context_id,
        ),
        `docs.rev: no matching revision ${rev} for Doc ${doc_id} in context ${context_id}`,
      );
    }
  }

  // Các phần tùy chọn này chưa có thực thể trong mẫu đợt 3.
  for (const [table, fields] of Object.entries({
    idea_uses: ["anchor_id"],
    tl_scenes: ["lane_id"],
    tl_mentions: ["chapter_id", "scene_part_id", "anchor_id"],
    pub_records: ["edition_id"],
  })) {
    for (const field of fields) {
      checkLinks(data, table, field, []);
    }
  }

  const kinds = new Map(
    data.objects.map(({ object_id, kind }) => [object_id, kind]),
  );
  for (const ref of data.scope_shared_refs) {
    assert.equal(kinds.get(ref.object_id), ref.object_kind);
  }
  for (const use of data.idea_uses) {
    assert.equal(kinds.get(use.target_id), use.target_kind);
  }
  for (const mention of data.tl_mentions) {
    assert.equal(kinds.get(mention.subject_id), mention.subject_kind);
  }
}

const ids = (rows, field) => new Set(rows.map((row) => row[field]));
const own = (id) => workspace.objects.find(({ object_id }) => object_id === id);
function sharedInStory(kind) {
  return ids(
    workspace.scope_shared_refs.filter(
      ({ using_scope_id, object_kind }) =>
        using_scope_id === story.story_id && object_kind === kind,
    ),
    "object_id",
  );
}

test("P-D06 closes sample references including the existing review item", () => {
  assert.ok(workspace.objects, "missing round-three objects");
  checkReferences(workspace);
});

test("P-D06 shared reference rows have the exact SQLite columns", () => {
  const ddl = readFileSync(structureDdl, "utf8");
  const [createTable] =
    ddl.match(/^CREATE TABLE scope_shared_refs \([\s\S]*?;/mu) ?? [];
  assert.ok(createTable, "missing scope_shared_refs DDL");

  const db = new DatabaseSync(":memory:");
  try {
    db.exec(createTable);
    const columns = db.prepare("PRAGMA table_info(scope_shared_refs)").all();
    const expectedKeys = columns.map(({ name }) => name).sort();
    for (const ref of workspace.scope_shared_refs) {
      assert.deepEqual(Object.keys(ref).sort(), expectedKeys, ref.object_id);
    }
  } finally {
    db.close();
  }
});

const missingId = "ffffffff-ffff-4fff-8fff-ffffffffffff";
const sourceRevision = workspace.doc_revisions.find(
  ({ doc_id }) => doc_id === workspace.docs[0].doc_id,
).revision_id;

for (const [label, field, value, expected] of [
  ["an absent revision", "rev", missingId, /docs\.rev: no matching revision/u],
  ["an absent context", "context_id", missingId, /docs\.context_id: missing/u],
  [
    "another Doc's revision",
    "rev",
    sourceRevision,
    /docs\.rev: no matching revision/u,
  ],
  [
    "the right revision in another context",
    "context_id",
    workspace.library_context_id,
    /docs\.rev: no matching revision/u,
  ],
]) {
  test(`P-D06 rejects an EN Doc with ${label}`, () => {
    const broken = structuredClone(workspace);
    broken.docs.find(({ language_tag }) => language_tag === "en")[field] =
      value;
    assert.throws(() => checkReferences(broken), expected);
  });
}

test("P-D06 rejects an idea use whose target UUID is absent", () => {
  assert.ok(workspace.idea_uses?.length, "missing round-three idea uses");
  const broken = structuredClone(workspace);
  broken.idea_uses[0].target_id = missingId;
  assert.throws(
    () => checkReferences(broken),
    /idea_uses\.target_id: missing ffffffff-ffff-4fff-8fff-ffffffffffff/u,
  );
});

test("P-D06 uses registered codes for the six modules", () => {
  assert.ok(workspace.ideas?.length, "missing round-three ideas");
  const result = spawnSync(
    process.platform === "win32" ? "python" : "python3",
    [
      "-c",
      "import json, pathlib, sys, tomllib; print(json.dumps(tomllib.loads(pathlib.Path(sys.argv[1]).read_text(encoding='utf-8'))))",
      fileURLToPath(catalog),
    ],
    { encoding: "utf8" },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const codes = JSON.parse(result.stdout);
  for (const { kind, owner_part } of workspace.objects) {
    assert.equal(KIND[kind], kind);
    assert.equal(codes.kind[kind]?.chu, owner_part, kind);
  }
  for (const { lifecycle_code, status_code } of workspace.ideas) {
    assert.ok(codes.m01.idea.lifecycle_code.includes(lifecycle_code));
    assert.equal(status_code, "unused");
  }
  for (const { use_code } of workspace.idea_uses) {
    assert.ok(codes.m01.idea.use_code.includes(use_code));
  }
  for (const { type_code } of workspace.wiki_profile_types) {
    assert.ok(Object.hasOwn(codes.wiki_type, type_code));
  }
  for (const { type_code } of workspace.tl_scenes) {
    assert.ok(Object.hasOwn(codes.tl_scene_type, type_code));
  }
  const journal = codes.n6.journal;
  for (const session of workspace.act_sessions) {
    assert.equal(session.source_code, journal.source_code);
    assert.equal(session.rule_version, journal.rule_version);
    assert.ok(journal.end_reason.includes(session.end_reason));
  }
  for (const span of workspace.act_spans) {
    assert.equal(span.area_code, journal.area_code);
    assert.equal(span.activity_code, journal.activity_code);
  }
});

test("P-D06 provides tagged private and shared ideas with three used ideas", () => {
  assert.equal(workspace.ideas?.length, 12);
  assert.deepEqual(
    new Set(workspace.ideas.map(({ idea_id }) => own(idea_id).owner_scope_id)),
    new Set([workspace.library_id, story.story_id]),
  );
  assert.deepEqual(
    ids(workspace.idea_tag_links, "idea_id"),
    ids(workspace.ideas, "idea_id"),
  );
  assert.deepEqual(
    sharedInStory(KIND.idea),
    ids(
      workspace.ideas.filter(
        ({ idea_id }) => own(idea_id).owner_scope_id === workspace.library_id,
      ),
      "idea_id",
    ),
  );
  for (const { idea_id, tag_id } of workspace.idea_tag_links) {
    const tag = workspace.idea_tags.find((row) => row.tag_id === tag_id);
    assert.equal(tag.scope_id, own(idea_id).owner_scope_id);
  }
  const used = workspace.idea_uses.filter(
    ({ detached_utc_ms, use_code }) =>
      detached_utc_ms === null && use_code === "used",
  );
  assert.equal(ids(used, "idea_id").size, 3);
  assert.ok(used.every(({ was_used }) => was_used === 1));
  assert.ok(
    workspace.idea_uses.some(({ use_code }) => use_code === "reference"),
  );
});

test("P-D06 provides ten wiki profiles with shared ownership, aliases and a merge", () => {
  assert.equal(workspace.wiki_profiles?.length, 10);
  assert.equal(
    workspace.wiki_profiles.filter(
      ({ profile_id }) =>
        own(profile_id).owner_scope_id === workspace.library_id,
    ).length,
    2,
  );
  assert.ok(
    workspace.wiki_names.some(({ name_role }) => name_role === "alias"),
  );
  assert.deepEqual(
    sharedInStory(KIND.wiki_profile),
    ids(
      workspace.wiki_profiles.filter(
        ({ profile_id }) =>
          own(profile_id).owner_scope_id === workspace.library_id,
      ),
      "profile_id",
    ),
  );
  assert.equal(workspace.wiki_merges.length, 1);
  assert.equal(workspace.wiki_redirects.length, 1);
  const [merge] = workspace.wiki_merges;
  const [redirect] = workspace.wiki_redirects;
  assert.equal(merge.undone_utc_ms, null);
  assert.equal(redirect.merge_id, merge.merge_id);
  assert.equal(redirect.from_profile_id, merge.merged_profile_id);
  assert.equal(redirect.to_profile_id, merge.kept_profile_id);
  assert.notEqual(redirect.from_profile_id, redirect.to_profile_id);
  assert.equal(
    own(redirect.from_profile_id).owner_scope_id,
    own(redirect.to_profile_id).owner_scope_id,
  );
});

test("P-D06 provides eight Timeline scenes, two unallocated and an Arc", () => {
  assert.equal(workspace.tl_scenes?.length, 8);
  assert.ok(
    workspace.tl_scenes.every(
      ({ context_id }) => context_id === story.context_id,
    ),
  );
  assert.ok(
    workspace.tl_scenes.every(
      ({ planning_code }) => planning_code === "planned",
    ),
  );
  const unallocated = workspace.tl_scenes.filter(
    ({ volume_id }) => volume_id === null,
  );
  assert.equal(unallocated.length, 2);
  assert.ok(
    unallocated.every(({ planning_code }) => planning_code === "planned"),
  );
  assert.equal(workspace.tl_arcs.length, 1);
  assert.ok(workspace.tl_arc_members.length > 0);
});

const localDay = (utcMs, offset) =>
  new Date(utcMs + offset * 60_000).toISOString().slice(0, 10);

test("P-D06 shows ten writing sessions, a split at local midnight and a manual entry", () => {
  const sessions = workspace.act_sessions?.filter(
    ({ session_kind }) => session_kind === "writing",
  );
  assert.equal(sessions?.length, 10);
  assert.deepEqual([...ids(sessions, "local_day")].sort(), [
    "2026-12-01",
    "2026-12-02",
    "2026-12-03",
    "2026-12-04",
    "2026-12-05",
  ]);
  for (const session of sessions) {
    assert.equal(session.scope_id, story.story_id);
    assert.equal(session.tz_offset_min, 420);
    assert.equal(
      localDay(session.started_utc_ms, session.tz_offset_min),
      session.local_day,
    );
  }
  const crossing = sessions.filter(
    ({ ended_utc_ms, tz_offset_min, local_day }) =>
      localDay(ended_utc_ms, tz_offset_min) !== local_day,
  );
  assert.equal(crossing.length, 1);
  const spans = workspace.act_spans
    .filter(({ session_id }) => session_id === crossing[0].session_id)
    .sort((a, b) => a.span_no - b.span_no);
  assert.equal(spans.length, 2);
  assert.equal(spans[0].end_utc_ms, spans[1].start_utc_ms);
  assert.match(
    new Date(spans[1].start_utc_ms).toISOString(),
    /T17:00:00\.000Z$/u,
  );
  assert.equal(spans[0].start_utc_ms, crossing[0].started_utc_ms);
  assert.equal(spans[1].end_utc_ms, crossing[0].ended_utc_ms);
  assert.equal(workspace.journey_manual_entries.length, 1);
  const [manual] = workspace.journey_manual_entries;
  assert.equal(manual.scope_id, story.story_id);
  assert.ok(ids(sessions, "local_day").has(manual.day));
  assert.ok(manual.minutes > 0);
});

test("P-D06 provides four publication records with one unbound and one removal", () => {
  assert.equal(workspace.pub_targets?.length, 1);
  assert.equal(workspace.pub_records.length, 4);
  const unbound = workspace.pub_records.filter(({ unbound }) => unbound === 1);
  const removals = workspace.pub_records.filter(
    ({ record_kind }) => record_kind === "unpublish",
  );
  assert.equal(unbound.length, 1);
  assert.equal(removals.length, 1);
  const linked = ids(workspace.pub_record_revisions, "publication_id");
  for (const record of workspace.pub_records) {
    assert.equal(record.target_id, workspace.pub_targets[0].target_id);
    assert.equal(
      linked.has(record.publication_id),
      record.unbound === 0 && record.record_kind !== "unpublish",
    );
  }
  for (const link of workspace.pub_record_revisions) {
    const record = workspace.pub_records.find(
      ({ publication_id }) => publication_id === link.publication_id,
    );
    const revision = workspace.doc_revisions.find(
      ({ revision_id }) => revision_id === link.revision_id,
    );
    assert.equal(revision.doc_id, link.doc_id);
    assert.equal(revision.context_id, record.context_id);
    assert.ok(
      workspace.chapter_docs.some(
        ({ chapter_id, context_id, doc_id }) =>
          chapter_id === record.chapter_id &&
          context_id === record.context_id &&
          doc_id === link.doc_id,
      ),
    );
    assert.ok(revision.saved_utc_ms <= record.published_utc_ms);
  }
  const removed = workspace.pub_records.find(
    ({ publication_id }) =>
      publication_id === removals[0].replaces_publication_id,
  );
  for (const key of ["context_id", "chapter_id", "target_id", "language_tag"]) {
    assert.equal(removed[key], removals[0][key]);
  }
  assert.ok(removed.published_utc_ms < removals[0].published_utc_ms);
});

test("P-D06 derives one stale EN version from the VI revision tip", () => {
  assert.equal(workspace.tr_sources?.length, 2);
  const [english, vietnamese] = ["translated_doc_id", "source_doc_id"].map(
    (field) => {
      assert.equal(ids(workspace.tr_sources, field).size, 1);
      return workspace.docs.find(
        ({ doc_id }) => doc_id === workspace.tr_sources[0][field],
      );
    },
  );
  assert.equal(english.language_tag, "en");
  assert.equal(vietnamese.language_tag, "vi");
  const placement = workspace.chapter_docs.find(
    ({ doc_id, role_code }) =>
      doc_id === english.doc_id && role_code === "translation",
  );
  assert.ok(
    workspace.chapter_docs.some(
      ({ chapter_id, doc_id, role_code }) =>
        chapter_id === placement.chapter_id &&
        doc_id === vietnamese.doc_id &&
        role_code === "main",
    ),
  );
  const stale = [];
  for (const source of workspace.tr_sources) {
    assert.equal(source.active, 1);
    const translated = workspace.doc_versions.find(
      ({ version_id }) => version_id === source.translated_version_id,
    );
    assert.equal(translated.doc_id, english.doc_id);
    const revision = workspace.doc_revisions.find(
      ({ revision_id }) => revision_id === source.source_revision_id,
    );
    assert.equal(revision.doc_id, vietnamese.doc_id);
    const tip = workspace.doc_version_tips.find(
      ({ version_id, context_id }) =>
        version_id === revision.version_id && context_id === source.context_id,
    );
    assert.equal(tip.doc_id, vietnamese.doc_id);
    if (tip.revision_id !== revision.revision_id) {
      stale.push(translated.version_no);
      const next = workspace.doc_revisions.find(
        ({ revision_id }) => revision_id === tip.revision_id,
      );
      assert.equal(next.version_id, revision.version_id);
      assert.equal(next.parent_revision_id, revision.revision_id);
      assert.ok(next.saved_utc_ms > revision.saved_utc_ms);
    }
    assert.ok(!Object.hasOwn(source, "status"));
  }
  assert.deepEqual(stale, [2]);
});
