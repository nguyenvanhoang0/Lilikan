// Phiếu P-D08: nơi chốn, cấp bậc, kỹ năng, giới tính và gia đình của mẫu «Mùa gió chướng».
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import { KIND } from "../types/gen/codes.ts";

const workspace = JSON.parse(
  readFileSync(new URL("./workspace.json", import.meta.url), "utf8"),
);
const ddlDir = new URL(
  "../../../../docs/phat-trien/sqlite/workspace/",
  import.meta.url,
);
const missingId = "ffffffff-ffff-4fff-8fff-ffffffffffff";

const [story] = workspace.stories;
const FIRST = "Bên kia mùa nước lớn";
const SECOND = "Cầu Bến Gió";

const WORLD_TABLES = [
  "wiki_attribute_defs",
  "wiki_attribute_options",
  "wiki_attributes",
  "rel_rank_systems",
  "rel_ranks",
  "rel_rank_holdings",
  "rel_skill_trees",
  "rel_skill_nodes",
  "rel_skill_prereqs",
  "rel_skill_learned",
];
// Ba bảng P-D07 đã có mà phiếu này nối thêm hàng.
const LOADED_TABLES = [
  ...WORLD_TABLES,
  "rel_types",
  "rel_relations",
  "rel_spans",
];

function openMigrated() {
  const db = new DatabaseSync(":memory:");
  // Chỉ kiểm hình dạng, CHECK và UNIQUE; tham chiếu do checkReferences kiểm vì mẫu không mang đủ bảng nền.
  db.exec("PRAGMA foreign_keys = OFF;");
  const dirs = readdirSync(ddlDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map(({ name }) => name)
    // Dãy `nen` tạo bảng cho mọi mô-đun nên chạy trước.
    .sort(
      (a, b) => Number(b === "nen") - Number(a === "nen") || (a < b ? -1 : 1),
    );
  for (const dir of dirs) {
    const url = new URL(`${dir}/`, ddlDir);
    for (const file of readdirSync(url)
      .filter((name) => name.endsWith(".sql"))
      .sort()) {
      db.exec(readFileSync(new URL(file, url), "utf8"));
    }
  }
  return db;
}

// Nạp nguyên văn các hàng vào schema thật, để chỉ mục duy nhất và CHECK tự bắt lỗi.
function loadIntoSqlite(data) {
  const db = openMigrated();
  try {
    for (const table of LOADED_TABLES) {
      const columns = db.prepare(`PRAGMA table_info(${table})`).all();
      const names = columns.map(({ name }) => name);
      const insert = db.prepare(
        `INSERT INTO ${table} (${names.join(", ")}) VALUES (${names.map(() => "?").join(", ")})`,
      );
      for (const row of data[table]) {
        assert.deepEqual(Object.keys(row).sort(), [...names].sort(), table);
        insert.run(
          ...columns.map(({ name, type }) =>
            type === "BLOB" && row[name] !== null
              ? Buffer.from(row[name].replaceAll("-", ""), "hex")
              : row[name],
          ),
        );
      }
    }
  } finally {
    db.close();
  }
}

// Khóa ghép viết thành danh sách trường: [trường, bảng đích, trường đích].
const REFERENCES = [
  ["wiki_attribute_defs", ["scope_id"], "scopes", ["story_id"]],
  [
    "wiki_attribute_options",
    ["scope_id", "attribute_code"],
    "wiki_attribute_defs",
  ],
  ["wiki_attributes", ["profile_id"], "wiki_profiles"],
  ["rel_types", ["type_id"], "objects", ["object_id"]],
  ["rel_relations", ["type_id"], "rel_types"],
  ["rel_relations", ["relation_id"], "objects", ["object_id"]],
  ["rel_relations", ["source_id"], "wiki_profiles", ["profile_id"]],
  ["rel_relations", ["target_id"], "wiki_profiles", ["profile_id"]],
  ["rel_spans", ["context_id", "relation_id"], "rel_relations"],
  ["rel_rank_systems", ["system_id"], "objects", ["object_id"]],
  ["rel_rank_systems", ["scope_id"], "scopes", ["story_id"]],
  ["rel_ranks", ["system_id"], "rel_rank_systems"],
  [
    "rel_ranks",
    ["system_id", "parent_rank_id"],
    "rel_ranks",
    ["system_id", "rank_id"],
  ],
  ["rel_rank_holdings", ["context_id"], "contexts"],
  ["rel_rank_holdings", ["system_id"], "rel_rank_systems"],
  // Bậc phải thuộc đúng hệ của lần giữ, không chỉ là một bậc có thật.
  ["rel_rank_holdings", ["system_id", "rank_id"], "rel_ranks"],
  [
    "rel_rank_holdings",
    ["holder_id", "holder_kind"],
    "objects",
    ["object_id", "kind"],
  ],
  ["rel_rank_holdings", ["from_chapter_id"], "chapters", ["chapter_id"]],
  ["rel_rank_holdings", ["from_scene_id"], "tl_scenes", ["scene_id"]],
  ["rel_skill_trees", ["tree_id"], "objects", ["object_id"]],
  ["rel_skill_trees", ["scope_id"], "scopes", ["story_id"]],
  ["rel_skill_nodes", ["tree_id"], "rel_skill_trees"],
  ["rel_skill_nodes", ["profile_id"], "wiki_profiles"],
  ["rel_skill_prereqs", ["tree_id", "node_id"], "rel_skill_nodes"],
  [
    "rel_skill_prereqs",
    ["tree_id", "requires_node_id"],
    "rel_skill_nodes",
    ["tree_id", "node_id"],
  ],
  ["rel_skill_learned", ["context_id"], "contexts"],
  ["rel_skill_learned", ["tree_id", "node_id"], "rel_skill_nodes"],
  [
    "rel_skill_learned",
    ["learner_id", "learner_kind"],
    "objects",
    ["object_id", "kind"],
  ],
  ["rel_skill_learned", ["from_chapter_id"], "chapters", ["chapter_id"]],
  ["rel_skill_learned", ["from_scene_id"], "tl_scenes", ["scene_id"]],
];

const keyOf = (row, fields) => fields.map((field) => row[field]).join(":");

function checkReferences(data) {
  const targets = {
    ...data,
    scopes: [{ story_id: data.library_id }, ...data.stories],
    contexts: [{ context_id: data.library_context_id }, ...data.stories],
  };
  for (const [table, fields, target, targetFields = fields] of REFERENCES) {
    assert.ok(Array.isArray(data[table]), `missing table ${table}`);
    const known = new Set(
      targets[target].map((row) => keyOf(row, targetFields)),
    );
    for (const row of data[table]) {
      // Khóa ghép có cột trống thì không tham chiếu, như SQLite.
      if (fields.some((field) => row[field] === null)) continue;
      assert.ok(
        known.has(keyOf(row, fields)),
        `${table}.${fields.at(-1)}: missing ${keyOf(row, fields)}`,
      );
    }
  }

  const objects = new Map(data.objects.map((row) => [row.object_id, row]));
  for (const [table, field, kind] of [
    ["rel_rank_systems", "system_id", KIND.rel_rank_system],
    ["rel_skill_trees", "tree_id", KIND.rel_skill_tree],
    ["rel_types", "type_id", KIND.rel_type],
    ["rel_relations", "relation_id", KIND.rel_relation],
  ]) {
    for (const row of data[table]) {
      const object = objects.get(row[field]);
      assert.equal(object.kind, kind, `${table}.${field}: wrong kind`);
      assert.equal(object.owner_part, "m03_rel");
    }
  }
}

function assertAcyclic(edges, label) {
  const next = Map.groupBy(edges, ([from]) => from);
  const done = new Set();
  const visit = (node, path) => {
    assert.ok(!path.includes(node), `${label}: cycle at ${node}`);
    if (done.has(node)) return;
    for (const [, to] of next.get(node) ?? []) visit(to, [...path, node]);
    done.add(node);
  };
  for (const node of next.keys()) visit(node, []);
}

function relationsOf(data, code) {
  const type = data.rel_types.find((row) => row.builtin_code === code);
  assert.ok(type, `missing relation type ${code}`);
  return data.rel_relations.filter((row) => row.type_id === type.type_id);
}

function checkRules(data) {
  const labels = Map.groupBy(data.wiki_profile_types, (row) => row.profile_id);
  const hasLabel = (id, allowed) =>
    (labels.get(id) ?? []).some(({ type_code }) => allowed.includes(type_code));

  for (const row of data.rel_relations) {
    const type = data.rel_types.find(({ type_id }) => type_id === row.type_id);
    assert.ok(
      hasLabel(row.source_id, JSON.parse(type.from_types)) &&
        hasLabel(row.target_id, JSON.parse(type.to_types)),
      `rel_relations: wrong profile type in ${row.relation_id}`,
    );
    if (row.variant !== null) {
      assert.ok(
        JSON.parse(type.variants).includes(row.variant),
        `rel_relations.variant: unknown ${row.variant}`,
      );
    }
  }
  for (const code of ["inside", "parent"]) {
    assertAcyclic(
      relationsOf(data, code).map((row) => [row.source_id, row.target_id]),
      code,
    );
  }

  for (const row of data.rel_rank_holdings) {
    const system = data.rel_rank_systems.find(
      ({ system_id }) => system_id === row.system_id,
    );
    assert.ok(
      hasLabel(row.holder_id, [system.applies_to]),
      "rel_rank_holdings.holder_id: wrong profile type",
    );
  }

  for (const [node, rows] of Map.groupBy(
    data.rel_skill_prereqs,
    (row) => row.node_id,
  )) {
    assert.equal(
      new Set(rows.map(({ mode }) => mode)).size,
      1,
      `rel_skill_prereqs.mode: mixed for ${node}`,
    );
  }
  assertAcyclic(
    data.rel_skill_prereqs.map((row) => [row.node_id, row.requires_node_id]),
    "rel_skill_prereqs",
  );

  for (const row of data.wiki_attributes) {
    const definition = data.wiki_attribute_defs.find(
      ({ scope_id, attribute_code }) =>
        scope_id === story.story_id && attribute_code === row.attribute_code,
    );
    assert.ok(definition, `wiki_attributes: undefined ${row.attribute_code}`);
    assert.ok(
      data.wiki_attribute_options.some(
        (option) =>
          option.scope_id === definition.scope_id &&
          option.attribute_code === row.attribute_code &&
          option.option_id === JSON.parse(row.value),
      ),
      `wiki_attributes.value: not an option ID ${row.value}`,
    );
  }
}

function checkWorld(data) {
  checkReferences(data);
  checkRules(data);
  loadIntoSqlite(data);
}

const profileId = (title) => {
  const row = workspace.wiki_profiles.find((item) => item.title === title);
  assert.ok(row, `missing profile ${title}`);
  return row.profile_id;
};
const titleOf = (id) =>
  workspace.wiki_profiles.find(({ profile_id }) => profile_id === id).title;
const chapterTitle = (id) =>
  workspace.chapters.find(({ chapter_id }) => chapter_id === id)?.title ?? null;
const nodeName = (id) =>
  workspace.rel_skill_nodes.find(({ node_id }) => node_id === id).name;

test("P-D08 world tables load into the migrated SQLite schema", () => {
  for (const table of WORLD_TABLES) {
    assert.ok(workspace[table]?.length > 0, `empty table ${table}`);
  }
  checkWorld(workspace);
});

test("P-D08 puts Bến Gió in Làng Hạ in Châu Hải Đông for the whole story", () => {
  const inside = relationsOf(workspace, "inside");
  assert.deepEqual(
    inside.map((row) => [titleOf(row.source_id), titleOf(row.target_id)]),
    [
      ["Bến Gió", "Làng Hạ"],
      ["Làng Hạ", "Châu Hải Đông"],
    ],
  );
  const ids = new Set(inside.map(({ relation_id }) => relation_id));
  assert.ok(workspace.rel_spans.every((row) => !ids.has(row.relation_id)));
});

test("P-D08 gives one rank system with a holder who leaves it", () => {
  assert.deepEqual(
    workspace.rel_rank_systems.map((row) => [row.name, row.applies_to]),
    [["Tay nghề sông nước", "character"]],
  );
  const ranks = workspace.rel_ranks.toSorted((a, b) => a.sort - b.sort);
  assert.deepEqual(
    ranks.map(({ name }) => name),
    ["Phụ chèo", "Tay lái", "Lái cả"],
  );
  assert.deepEqual(
    workspace.rel_rank_holdings.map((row) => [
      titleOf(row.holder_id),
      ranks.find(({ rank_id }) => rank_id === row.rank_id)?.name ?? null,
      chapterTitle(row.from_chapter_id),
    ]),
    [
      ["Ông Sáu", "Lái cả", FIRST],
      ["Ông Sáu", null, SECOND],
      ["Hạnh", "Phụ chèo", SECOND],
    ],
  );
});

test("P-D08 gives a four-skill tree, a skill learned early and a skill lost", () => {
  assert.deepEqual(
    workspace.rel_skill_trees.map(({ name }) => name),
    ["Nghề sông"],
  );
  assert.deepEqual(
    workspace.rel_skill_nodes
      .toSorted((a, b) => a.sort - b.sort)
      .map(({ name }) => name),
    ["Chèo xuồng", "Bơi", "Đọc con nước", "Vượt nước lớn"],
  );
  assert.deepEqual(
    workspace.rel_skill_prereqs.map((row) => [
      nodeName(row.node_id),
      nodeName(row.requires_node_id),
      row.mode,
    ]),
    [
      ["Đọc con nước", "Chèo xuồng", "all"],
      ["Vượt nước lớn", "Đọc con nước", "all"],
      ["Vượt nước lớn", "Bơi", "all"],
    ],
  );
  assert.deepEqual(
    workspace.rel_skill_learned.map((row) => [
      titleOf(row.learner_id),
      nodeName(row.node_id),
      chapterTitle(row.from_chapter_id),
      row.lost,
    ]),
    [
      ["Hạnh", "Chèo xuồng", FIRST, 0],
      ["Hạnh", "Vượt nước lớn", SECOND, 0],
      ["Ông Sáu", "Đọc con nước", FIRST, 0],
      ["Ông Sáu", "Đọc con nước", SECOND, 1],
    ],
  );
});

test("P-D08 stores gender as an option ID and leaves the merged profile empty", () => {
  assert.deepEqual(
    workspace.wiki_attribute_defs.map((row) => [
      row.scope_id,
      row.attribute_code,
      row.value_kind,
      row.builtin,
    ]),
    [[story.story_id, "gender", "option", 1]],
  );
  assert.deepEqual(
    workspace.wiki_attribute_options.map((row) => [row.builtin_code, row.name]),
    [
      ["male", "Nam"],
      ["female", "Nữ"],
      ["other", "Khác"],
    ],
  );
  const codeOf = new Map(
    workspace.wiki_attribute_options.map((row) => [
      row.option_id,
      row.builtin_code,
    ]),
  );
  assert.ok(
    workspace.wiki_attributes.every((row) => row.section_code === "overview"),
  );
  assert.deepEqual(
    workspace.wiki_attributes.map((row) => [
      titleOf(row.profile_id),
      codeOf.get(JSON.parse(row.value)),
    ]),
    [
      ["Hạnh", "female"],
      ["Ông Sáu", "male"],
      ["Cha Hạnh", "male"],
      ["Mẹ Hạnh", "female"],
    ],
  );
});

test("P-D08 gives three generations, one adoption and one ended marriage", () => {
  assert.deepEqual(
    relationsOf(workspace, "parent").map((row) => [
      titleOf(row.source_id),
      titleOf(row.target_id),
      row.variant,
    ]),
    [
      ["Cha Hạnh", "Hạnh", null],
      ["Mẹ Hạnh", "Hạnh", null],
      ["Ông Sáu", "Cha Hạnh", "nuôi"],
    ],
  );
  const spouses = relationsOf(workspace, "spouse");
  assert.equal(spouses.length, 1);
  assert.deepEqual(
    new Set([spouses[0].source_id, spouses[0].target_id]),
    new Set([profileId("Cha Hạnh"), profileId("Mẹ Hạnh")]),
  );
  const spans = workspace.rel_spans.filter(
    (row) => row.relation_id === spouses[0].relation_id,
  );
  assert.deepEqual(
    spans.map((row) => [
      row.start_mode,
      row.end_mode,
      chapterTitle(row.end_chapter_id),
    ]),
    [["unknown", "chapter", FIRST]],
  );
  // Chỉ hôn nhân có khoảng; cha mẹ là suốt Truyện.
  const parents = new Set(
    relationsOf(workspace, "parent").map(({ relation_id }) => relation_id),
  );
  assert.ok(workspace.rel_spans.every((row) => !parents.has(row.relation_id)));
});

for (const [table, fields] of REFERENCES) {
  if (!WORLD_TABLES.includes(table)) continue;
  const field =
    fields.at(-1) === "holder_kind"
      ? "holder_id"
      : fields.at(-1) === "learner_kind"
        ? "learner_id"
        : fields.at(-1);
  test(`P-D08 rejects a missing ${table}.${field} (${fields.join(" + ")})`, () => {
    const broken = structuredClone(workspace);
    assert.ok(broken[table]?.length > 0, `empty table ${table}`);
    broken[table][0][field] = missingId;
    assert.throws(() => checkReferences(broken), {
      message: new RegExp(`^${table}\\.\\w+: missing `, "u"),
    });
  });
}

function rejects(name, breakIt, message) {
  test(`P-D08 rejects ${name}`, () => {
    checkWorld(workspace);
    const broken = structuredClone(workspace);
    breakIt(broken);
    assert.throws(() => checkWorld(broken), message);
  });
}

// Bản sao một hàng, chỉ đổi khóa chính, thì trùng mốc.
const duplicate = (rows, key) => rows.push({ ...rows[0], [key]: missingId });

rejects(
  "two rank holdings from the same point",
  (data) => duplicate(data.rel_rank_holdings, "holding_id"),
  /UNIQUE constraint failed: index 'ux_rel_rank_holdings_start'/u,
);
rejects(
  "two learned rows from the same point",
  (data) => duplicate(data.rel_skill_learned, "learn_id"),
  /UNIQUE constraint failed: index 'ux_rel_skill_learned_start'/u,
);
rejects(
  "a skill mixing all and any",
  (data) => {
    data.rel_skill_prereqs.at(-1).mode = "any";
  },
  /rel_skill_prereqs\.mode: mixed/u,
);
rejects(
  "a prerequisite cycle through three skills",
  (data) => {
    const id = (name) =>
      data.rel_skill_nodes.find((row) => row.name === name).node_id;
    data.rel_skill_prereqs.push({
      ...data.rel_skill_prereqs[0],
      node_id: id("Chèo xuồng"),
      requires_node_id: id("Vượt nước lớn"),
    });
  },
  /rel_skill_prereqs: cycle/u,
);
for (const code of ["inside", "parent"]) {
  rejects(
    `a cycle of ${code} relations`,
    (data) => {
      const rows = relationsOf(data, code);
      // Đầu trên cùng của chuỗi hai bậc quay về đầu dưới cùng.
      const lower = rows.find((row) =>
        rows.some((other) => other.source_id === row.target_id),
      );
      const upper = rows.find((row) => row.source_id === lower.target_id);
      data.rel_relations.push({
        ...lower,
        source_id: upper.target_id,
        target_id: lower.source_id,
      });
    },
    new RegExp(`${code}: cycle`, "u"),
  );
}
rejects(
  "a rank of another system",
  (data) => {
    const other = { ...data.rel_rank_systems[0], system_id: missingId };
    const object = data.objects.find(
      (row) => row.object_id === data.rel_rank_systems[0].system_id,
    );
    data.objects.push({ ...object, object_id: missingId });
    data.rel_rank_systems.push(other);
    data.rel_ranks[0].system_id = missingId;
    data.rel_rank_holdings.find((row) => row.rank_id !== null).rank_id =
      data.rel_ranks[0].rank_id;
  },
  /rel_rank_holdings\.rank_id: missing/u,
);
rejects(
  "a gender written as its code",
  (data) => {
    data.wiki_attributes[0].value = '"female"';
  },
  /wiki_attributes\.value: not an option ID/u,
);
