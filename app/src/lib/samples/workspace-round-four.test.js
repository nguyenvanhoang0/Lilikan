import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { KIND } from "../types/gen/codes.ts";

const workspace = JSON.parse(
  readFileSync(new URL("./workspace.json", import.meta.url), "utf8"),
);
const sqliteDir = new URL(
  "../../../../docs/phat-trien/sqlite/",
  import.meta.url,
);
const catalogUrl = new URL("danh_muc_ma.toml", sqliteDir);
const workspaceDdlDir = new URL("workspace/", sqliteDir);
const schemaDir = new URL("json/", sqliteDir);
const missingId = "ffffffff-ffff-4fff-8fff-ffffffffffff";

const [story] = workspace.stories;
const firstChapter = workspace.chapters.find(
  ({ title }) => title === "Bên kia mùa nước lớn",
);
const secondChapter = workspace.chapters.find(
  ({ title }) => title === "Cầu Bến Gió",
);
const profileByTitle = (title) =>
  workspace.wiki_profiles.find((row) => row.title === title);

const NEW_TABLES = [
  "archive_ops",
  "archive_op_items",
  "rel_types",
  "rel_relations",
  "rel_spans",
  "cal_calendars",
  "cal_levels",
  "cal_namings",
  "cal_regions",
  "cal_world_lines",
  "cal_scene_times",
  "prop_propositions",
  "prop_answers",
  "prop_participants",
  "prop_turns",
  "prop_turn_people",
  "moc_fact_states",
];

const MIGRATION_DIRS = [
  "nen",
  "m01_idea",
  "m02_wiki",
  "m03_rel",
  "m04_tl",
  "m05_cal",
  "m06_prop",
  "m07_moc",
  "m09_pub",
  "m10_tr",
];

// Khoảng 01/12/2026 00:00:00.000 .. 05/12/2026 23:59:59.999 (UTC+07:00).
const MIN_UTC_MS = Date.parse("2026-12-01T00:00:00+07:00");
const MAX_UTC_MS = Date.parse("2026-12-05T23:59:59.999+07:00");

// Bản sao phần cần dùng của mẫu `amduong` từ
// crates/lilikan-core/src/modules/m05_cal/templates.json (app/ không trỏ sang crates/).
// Neo đầu Truyện (t = 0) lấy theo Mục tiêu và Bất biến 8 của P-M46.
const AMDUONG_TEMPLATE = {
  anchor: { t: 0 },
  world_min_per_unit: 1,
  levels: [
    {
      level_id: "phut",
      name: "phút",
      parent_level_id: "gio",
      count_from: 0,
      astro_length: null,
      sort: 0,
      level_kind: "one",
      spec: { unit: "flow" },
    },
    {
      level_id: "gio",
      name: "giờ",
      parent_level_id: "ngay",
      count_from: 0,
      astro_length: null,
      sort: 1,
      level_kind: "even",
      spec: { from: "phut", n: 60, leap: [], phase: 0 },
    },
    {
      level_id: "ngay",
      name: "ngày",
      parent_level_id: "thang",
      count_from: 1,
      astro_length: null,
      sort: 2,
      level_kind: "even",
      spec: { from: "gio", n: 24, leap: [], phase: 0 },
    },
    {
      level_id: "thang",
      name: "tháng",
      parent_level_id: "nam",
      count_from: 1,
      astro_length: null,
      sort: 3,
      level_kind: "even",
      spec: { from: "ngay", n: 29.530589, leap: [], phase: 0 },
    },
    {
      level_id: "nam",
      name: "năm",
      parent_level_id: null,
      count_from: 1,
      astro_length: 12.368267,
      sort: 4,
      level_kind: "even",
      spec: { from: "thang", n: 12.368267, leap: [], phase: 0 },
    },
  ],
  display: {
    day: "ngày {ngay} {thangten} năm {cannam} · {canchi} · {gio:2}:{phut:2}",
    ngan: "{ngay} {thangten} {cannam} {gio:2}:{phut:2}",
    ngay: "{ngay}/{thang} {cannam}",
    gio: "{gio}h{phut:2}",
    moc: "{ngay}/{thang} {cannam}",
  },
};

function loadCatalog() {
  const result = spawnSync(
    process.platform === "win32" ? "python" : "python3",
    [
      "-c",
      "import json, pathlib, sys, tomllib; print(json.dumps(tomllib.loads(pathlib.Path(sys.argv[1]).read_text(encoding='utf-8'))))",
      fileURLToPath(catalogUrl),
    ],
    { encoding: "utf8" },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  return JSON.parse(result.stdout);
}

function validateJsonSchema(values, file, definition) {
  const result = spawnSync(
    process.platform === "win32" ? "python" : "python3",
    [
      "-c",
      `import json, pathlib, sys
from jsonschema import Draft202012Validator
from referencing import Registry, Resource
schema_dir = pathlib.Path(sys.argv[1])
registry = Registry()
for path in schema_dir.glob("*.schema.json"):
    doc = json.loads(path.read_text(encoding="utf-8"))
    registry = registry.with_resource(doc["$id"], Resource.from_contents(doc))
root = json.loads((schema_dir / sys.argv[2]).read_text(encoding="utf-8"))
schema = {"$ref": f"{root['$id']}#/$defs/{sys.argv[3]}"} if len(sys.argv) == 4 else root
validator = Draft202012Validator(schema, registry=registry)
for item in json.load(sys.stdin):
    validator.validate(item)`,
      fileURLToPath(schemaDir),
      file,
      ...(definition ? [definition] : []),
    ],
    { input: JSON.stringify(values), encoding: "utf8" },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr || file);
}

function floorDiv(numerator, denominator) {
  const q = numerator / denominator;
  const r = numerator % denominator;
  return r !== 0n && r < 0n !== denominator < 0n ? q - 1n : q;
}

// Quy đổi vị trí lịch Âm dương (bậc gom đều, không nhuận, phase = 0) sang phút thế giới
// theo đúng công thức số nguyên ở P-M46 Bất biến 2.
function lunarToWorldMin(calendar, position) {
  const levels = new Map(
    calendar.levels.map((level) => [level.level_id, level]),
  );
  const anchor = JSON.parse(calendar.anchor).t;
  assert.equal(anchor, 0, "expected story-start anchor t = 0");
  assert.equal(calendar.world_min_per_unit, 1, "expected 1 minute per unit");

  let x = 0n;
  for (const id of ["nam", "thang", "ngay", "gio", "phut"]) {
    const level = levels.get(id);
    assert.ok(level, `missing level ${id}`);
    const base = BigInt(level.count_from);
    const raw = position[id] ?? level.count_from;
    assert.ok(Number.isSafeInteger(raw), `non-integer ${id}: ${raw}`);
    const v = BigInt(raw) - base;
    assert.ok(v >= 0n, `below count_from for ${id}: ${raw}`);
    x += v;
    if (id !== "phut") {
      const spec = JSON.parse(level.spec);
      assert.equal(level.level_kind, "even", `${id} must be even`);
      assert.deepEqual(spec.leap, [], `${id} must not have leap rules`);
      assert.equal(spec.phase, 0, `${id} must have phase 0`);
      const nMicro = BigInt(Math.round(spec.n * 1_000_000));
      x = floorDiv(x * nMicro, 1_000_000n);
    }
  }
  return Number(x);
}

function checkLinks(data, table, field, targets, key = field) {
  const rows = data[table];
  assert.ok(Array.isArray(rows), `missing table ${table}`);
  const ids = new Set(targets.map((row) => row[key]));
  for (const row of rows) {
    const id = row[field];
    assert.ok(id === null || ids.has(id), `${table}.${field}: missing ${id}`);
  }
}

function checkRoundFourReferences(data) {
  for (const table of NEW_TABLES) {
    assert.ok(Array.isArray(data[table]), `missing table ${table}`);
  }
  const scopes = [{ story_id: data.library_id }, ...data.stories];
  const contexts = [{ context_id: data.library_context_id }, ...data.stories];
  const objectKinds = new Map(
    data.objects.map(({ object_id, kind }) => [object_id, kind]),
  );

  for (const [table, fields] of Object.entries({
    objects: {
      archive_op_id: [data.archive_ops, "op_id"],
    },
    archive_ops: {
      root_object_id: [data.objects, "object_id"],
      undo_of_op_id: [data.archive_ops, "op_id"],
    },
    archive_op_items: {
      op_id: [data.archive_ops, "op_id"],
      object_id: [data.objects, "object_id"],
    },
    rel_types: {
      type_id: [data.objects, "object_id"],
      scope_id: [scopes, "story_id"],
    },
    rel_relations: {
      context_id: [contexts],
      relation_id: [data.objects, "object_id"],
      type_id: [data.rel_types],
      source_id: [data.objects, "object_id"],
      target_id: [data.objects, "object_id"],
      proposition_id: [data.objects, "object_id"],
    },
    rel_spans: {
      context_id: [contexts],
      relation_id: [data.rel_relations],
      start_chapter_id: [data.chapters, "chapter_id"],
      start_scene_id: [data.objects, "object_id"],
      end_chapter_id: [data.chapters, "chapter_id"],
      end_scene_id: [data.objects, "object_id"],
    },
    cal_calendars: {
      calendar_id: [data.objects, "object_id"],
      scope_id: [scopes, "story_id"],
      owner_id: [data.objects, "object_id"],
      borrowed_from_id: [data.cal_calendars, "calendar_id"],
    },
    cal_levels: {
      calendar_id: [data.cal_calendars],
    },
    cal_namings: {
      calendar_id: [data.cal_calendars],
    },
    cal_regions: {
      calendar_id: [data.cal_calendars],
      place_id: [data.objects, "object_id"],
    },
    cal_world_lines: {
      context_id: [contexts],
      from_line_id: [data.cal_world_lines, "line_id"],
    },
    cal_scene_times: {
      context_id: [contexts],
      scene_id: [data.tl_scenes],
      line_id: [data.cal_world_lines],
      shown_calendar_id: [data.cal_calendars, "calendar_id"],
      place_id: [data.objects, "object_id"],
    },
    prop_propositions: {
      context_id: [contexts],
      proposition_id: [data.objects, "object_id"],
      start_chapter_id: [data.chapters, "chapter_id"],
      start_scene_id: [data.objects, "object_id"],
    },
    prop_answers: {
      context_id: [contexts],
      proposition_id: [data.prop_propositions],
      answer_profile_id: [data.objects, "object_id"],
    },
    prop_participants: {
      context_id: [contexts],
      proposition_id: [data.prop_propositions],
      subject_id: [data.objects, "object_id"],
    },
    prop_turns: {
      context_id: [contexts],
      proposition_id: [data.prop_propositions],
      chapter_id: [data.chapters],
      scene_id: [data.objects, "object_id"],
      leans_answer_id: [data.prop_answers, "answer_id"],
      implied_proposition_id: [data.prop_propositions, "proposition_id"],
      implied_answer_id: [data.prop_answers, "answer_id"],
    },
    prop_turn_people: {
      turn_id: [data.prop_turns],
      subject_id: [data.objects, "object_id"],
    },
    moc_fact_states: {
      context_id: [contexts],
      profile_id: [data.objects, "object_id"],
      start_chapter_id: [data.chapters, "chapter_id"],
      start_scene_id: [data.objects, "object_id"],
      start_event_id: [data.objects, "object_id"],
      end_chapter_id: [data.chapters, "chapter_id"],
      end_scene_id: [data.objects, "object_id"],
      end_event_id: [data.objects, "object_id"],
    },
  })) {
    for (const [field, [targets, key]] of Object.entries(fields)) {
      checkLinks(data, table, field, targets, key);
    }
  }

  // Ràng buộc archive_op_id <-> lifecycle = archived và có dòng archive_op_items.
  const archiveItems = new Set(
    data.archive_op_items.map(
      ({ op_id, object_id }) => `${op_id}:${object_id}`,
    ),
  );
  for (const obj of data.objects) {
    assert.equal(
      obj.lifecycle === "archived",
      obj.archive_op_id !== null,
      `objects.archive_op_id mismatch for ${obj.object_id}`,
    );
    if (obj.archive_op_id !== null) {
      assert.ok(
        archiveItems.has(`${obj.archive_op_id}:${obj.object_id}`),
        `missing archive_op_items entry for ${obj.archive_op_id}:${obj.object_id}`,
      );
    }
  }

  // Khóa ghép nội bộ của M3, M5, M6 và các cặp (*_id, *_kind).
  const relationPairs = new Set(
    data.rel_relations.map(
      ({ context_id, relation_id }) => `${context_id}:${relation_id}`,
    ),
  );
  for (const span of data.rel_spans) {
    assert.ok(
      relationPairs.has(`${span.context_id}:${span.relation_id}`),
      `rel_spans.relation_id: missing composite key ${span.context_id}:${span.relation_id}`,
    );
  }
  const levelPairs = new Set(
    data.cal_levels.map(
      ({ calendar_id, level_id }) => `${calendar_id}:${level_id}`,
    ),
  );
  for (const level of data.cal_levels) {
    assert.ok(
      level.parent_level_id === null ||
        levelPairs.has(`${level.calendar_id}:${level.parent_level_id}`),
      `cal_levels.parent_level_id: missing ${level.parent_level_id}`,
    );
  }
  for (const naming of data.cal_namings) {
    assert.ok(
      levelPairs.has(`${naming.calendar_id}:${naming.level_id}`),
      `cal_namings.level_id: missing ${naming.level_id}`,
    );
  }
  const calendarIds = new Set(data.cal_calendars.map((row) => row.calendar_id));
  for (const time of data.cal_scene_times) {
    for (const field of ["start_mark", "end_mark"]) {
      if (time[field] === null) continue;
      const mark = JSON.parse(time[field]);
      if (mark[0] === "at") {
        assert.ok(
          calendarIds.has(mark[1]),
          `cal_scene_times.${field}: missing calendar ${mark[1]}`,
        );
      }
    }
  }
  const propPairs = new Set(
    data.prop_propositions.map(
      ({ context_id, proposition_id }) => `${context_id}:${proposition_id}`,
    ),
  );
  const answerKeys = new Set(
    data.prop_answers.map(
      ({ context_id, proposition_id, answer_id, answer_version }) =>
        `${context_id}:${proposition_id}:${answer_id}:${answer_version}`,
    ),
  );
  for (const ans of data.prop_answers) {
    assert.ok(
      propPairs.has(`${ans.context_id}:${ans.proposition_id}`),
      `prop_answers.proposition_id: missing composite key`,
    );
    if (ans.answer_profile_id !== null) {
      assert.equal(
        objectKinds.get(ans.answer_profile_id),
        ans.answer_profile_kind,
      );
    }
  }
  for (const part of data.prop_participants) {
    assert.ok(
      propPairs.has(`${part.context_id}:${part.proposition_id}`),
      `prop_participants.proposition_id: missing composite key`,
    );
    assert.equal(objectKinds.get(part.subject_id), part.subject_kind);
  }
  for (const turn of data.prop_turns) {
    assert.ok(
      propPairs.has(`${turn.context_id}:${turn.proposition_id}`),
      `prop_turns.proposition_id: missing composite key`,
    );
    assert.equal(objectKinds.get(turn.scene_id), turn.scene_kind);
    if (turn.leans_answer_id !== null) {
      assert.ok(
        answerKeys.has(
          `${turn.context_id}:${turn.proposition_id}:${turn.leans_answer_id}:${turn.leans_version}`,
        ),
        `prop_turns.leans_answer_id: missing composite answer`,
      );
    }
  }
  for (const person of data.prop_turn_people) {
    assert.equal(person.is_reader === 1, person.subject_id === null);
    assert.equal(person.subject_id === null, person.subject_kind === null);
    if (person.subject_id !== null) {
      assert.equal(objectKinds.get(person.subject_id), person.subject_kind);
    }
  }
  for (const rel of data.rel_relations) {
    assert.equal(objectKinds.get(rel.source_id), rel.source_kind);
    assert.equal(objectKinds.get(rel.target_id), rel.target_kind);
  }
  for (const fact of data.moc_fact_states) {
    assert.equal(objectKinds.get(fact.profile_id), fact.profile_kind);
    JSON.parse(fact.value);
  }
}

function checkSceneTimes(data) {
  const calendars = new Map(
    data.cal_calendars.map((row) => [
      row.calendar_id,
      {
        ...row,
        levels: data.cal_levels.filter(
          (level) => level.calendar_id === row.calendar_id,
        ),
      },
    ]),
  );
  for (const row of data.cal_scene_times) {
    const startMark = JSON.parse(row.start_mark);
    assert.equal(startMark[0], "at");
    const startCal = calendars.get(startMark[1]);
    assert.ok(startCal, `missing calendar ${startMark[1]}`);
    const expectedStart = lunarToWorldMin(startCal, startMark[2]);
    assert.equal(
      row.start_world_min,
      expectedStart,
      `cal_scene_times.start_world_min mismatch for ${row.scene_id}`,
    );
    if (row.end_mark !== null) {
      const endMark = JSON.parse(row.end_mark);
      assert.equal(endMark[0], "at");
      const endCal = calendars.get(endMark[1]);
      assert.ok(endCal, `missing calendar ${endMark[1]}`);
      const expectedEnd = lunarToWorldMin(endCal, endMark[2]);
      assert.equal(
        row.end_world_min,
        expectedEnd,
        `cal_scene_times.end_world_min mismatch for ${row.scene_id}`,
      );
      assert.ok(row.end_world_min > row.start_world_min);
    } else {
      assert.equal(row.end_world_min, null);
    }
  }
}

function factCoversChapter(fact, chapterPos, positionById) {
  const startPos =
    fact.start_mode === "chapter"
      ? positionById.get(fact.start_chapter_id)
      : -Infinity;
  const endPos =
    fact.end_mode === "chapter"
      ? positionById.get(fact.end_chapter_id)
      : Infinity;
  return startPos <= chapterPos && chapterPos < endPos;
}

test("P-D07 round-four tables match the SQLite columns after all migrations", () => {
  const db = new DatabaseSync(":memory:");
  try {
    db.exec("PRAGMA foreign_keys = OFF;");
    for (const dir of MIGRATION_DIRS) {
      const dirUrl = new URL(`${dir}/`, workspaceDdlDir);
      const files = readdirSync(dirUrl)
        .filter((name) => name.endsWith(".sql"))
        .sort();
      for (const file of files) {
        db.exec(readFileSync(new URL(file, dirUrl), "utf8"));
      }
    }
    for (const table of NEW_TABLES) {
      assert.ok(Array.isArray(workspace[table]), `missing table ${table}`);
      assert.ok(workspace[table].length > 0, `empty table ${table}`);
      const expected = db
        .prepare(`PRAGMA table_info(${table})`)
        .all()
        .map(({ name }) => name)
        .sort();
      for (const row of workspace[table]) {
        assert.deepEqual(Object.keys(row).sort(), expected, table);
      }
    }
  } finally {
    db.close();
  }
});

test("P-D07 closes all round-four references and matches calendar math", () => {
  checkRoundFourReferences(workspace);
  checkSceneTimes(workspace);

  const marks = workspace.cal_scene_times.flatMap((row) =>
    [row.start_mark, row.end_mark]
      .filter(Boolean)
      .map((raw) => JSON.parse(raw)),
  );
  for (const region of workspace.cal_regions) {
    if (region.start_mark) marks.push(JSON.parse(region.start_mark));
    if (region.end_mark) marks.push(JSON.parse(region.end_mark));
  }
  validateJsonSchema(marks, "moc.schema.json");
  validateJsonSchema(
    workspace.cal_calendars.map((row) => JSON.parse(row.anchor)),
    "lich.schema.json",
    "anchor",
  );
  validateJsonSchema(
    workspace.cal_calendars.map((row) => JSON.parse(row.display)),
    "lich.schema.json",
    "display",
  );
});

for (const [table, field] of [
  ["archive_ops", "root_object_id"],
  ["archive_op_items", "op_id"],
  ["rel_types", "type_id"],
  ["rel_relations", "type_id"],
  ["rel_spans", "relation_id"],
  ["cal_calendars", "calendar_id"],
  ["cal_levels", "calendar_id"],
  ["cal_namings", "calendar_id"],
  ["cal_regions", "calendar_id"],
  ["cal_world_lines", "context_id"],
  ["cal_scene_times", "scene_id"],
  ["prop_propositions", "proposition_id"],
  ["prop_answers", "proposition_id"],
  ["prop_participants", "subject_id"],
  ["prop_turns", "scene_id"],
  ["prop_turn_people", "subject_id"],
  ["moc_fact_states", "profile_id"],
]) {
  test(`P-D07 rejects a missing reference in ${table}.${field}`, () => {
    const broken = structuredClone(workspace);
    const target = broken[table].find((row) => row[field] !== null);
    assert.ok(target, `no non-null ${table}.${field} row`);
    target[field] = missingId;
    assert.throws(() => checkRoundFourReferences(broken));
  });
}

test("P-D07 rejects a 1-minute drift in start_world_min and end_world_min", () => {
  const brokenStart = structuredClone(workspace);
  brokenStart.cal_scene_times[0].start_world_min += 1;
  assert.throws(
    () => checkSceneTimes(brokenStart),
    /cal_scene_times\.start_world_min mismatch/u,
  );

  const brokenEnd = structuredClone(workspace);
  const withEnd = brokenEnd.cal_scene_times.find(
    (row) => row.end_world_min !== null,
  );
  assert.ok(withEnd, "missing scene with end_world_min");
  withEnd.end_world_min -= 1;
  assert.throws(
    () => checkSceneTimes(brokenEnd),
    /cal_scene_times\.end_world_min mismatch/u,
  );
});

test("P-D07 uses registered catalog codes, valid timestamps and reused SQLite IDs", () => {
  const codes = loadCatalog();
  const sql = readFileSync(
    new URL("du_lieu_mau/workspace.sql", sqliteDir),
    "utf8",
  );

  for (const { kind, owner_part } of workspace.objects) {
    assert.equal(KIND[kind], kind);
    assert.equal(codes.kind[kind]?.chu, owner_part, kind);
  }
  for (const row of workspace.rel_types) {
    assert.ok(codes.m03.relation.family_no.includes(row.family_no));
  }
  for (const row of workspace.cal_calendars) {
    assert.ok(codes.m05.cal.template_code.includes(row.template_code));
    assert.equal(row.template_code, "amduong");
    assert.equal(row.world_min_per_unit, AMDUONG_TEMPLATE.world_min_per_unit);
    assert.deepEqual(JSON.parse(row.anchor), AMDUONG_TEMPLATE.anchor);
    assert.deepEqual(JSON.parse(row.display), AMDUONG_TEMPLATE.display);
    const levels = workspace.cal_levels
      .filter((level) => level.calendar_id === row.calendar_id)
      .sort((a, b) => a.sort - b.sort)
      .map(({ calendar_id: _cid, spec, ...rest }) => ({
        ...rest,
        spec: JSON.parse(spec),
      }));
    assert.deepEqual(levels, AMDUONG_TEMPLATE.levels);
  }
  for (const row of workspace.prop_propositions) {
    if (row.closed_reason !== null) {
      assert.ok(codes.m06.prop.closed_reason.includes(row.closed_reason));
    }
  }
  for (const row of workspace.prop_participants) {
    assert.ok(codes.m06.prop.participant_role.includes(row.role_code));
  }
  for (const row of workspace.prop_turns) {
    assert.ok(codes.m06.prop.turn_kind.includes(row.turn_kind));
    assert.ok(codes.m06.prop.orphan_code.includes(row.orphan_code));
  }
  for (const row of workspace.prop_turn_people) {
    assert.ok(codes.m06.prop.turn_role.includes(row.role_code));
    if (row.reaction_code !== null) {
      assert.ok(codes.m06.prop.reaction.includes(row.reaction_code));
    }
  }
  for (const row of workspace.moc_fact_states) {
    assert.match(row.attribute_code, /^[a-z][a-z0-9_.]{0,63}$/u);
    assert.ok(["author", "event", "anchor"].includes(row.basis_code));
  }

  for (const table of NEW_TABLES) {
    for (const row of workspace[table]) {
      for (const [key, value] of Object.entries(row)) {
        if (key.endsWith("_utc_ms") && value !== null) {
          assert.ok(
            value >= MIN_UTC_MS && value <= MAX_UTC_MS,
            `${table}.${key} out of 01/12-05/12/2026 UTC+07:00: ${value}`,
          );
        }
      }
    }
  }

  for (const [table, id] of [
    ["rel_types", "00000000-0000-0000-0000-000000000024"],
    ["rel_relations", "00000000-0000-0000-0000-000000000025"],
    ["rel_spans", "00000000-0000-0000-0000-0000000000fb"],
    ["cal_calendars", "00000000-0000-0000-0000-000000000028"],
    ["cal_world_lines", "00000000-0000-0000-0000-0000000000fc"],
    ["prop_propositions", "00000000-0000-0000-0000-00000000002a"],
    ["prop_answers", "00000000-0000-0000-0000-0000000000e1"],
    ["prop_turns", "00000000-0000-0000-0000-0000000000e2"],
    ["moc_fact_states", "00000000-0000-0000-0000-0000000000e5"],
  ]) {
    const blob = `X'${id.replaceAll("-", "").toUpperCase()}'`;
    assert.ok(sql.includes(blob), `SQL fixture does not contain ${id}`);
    assert.ok(
      workspace[table].some((row) => Object.values(row).includes(id)),
      `${table} must reuse ${id}`,
    );
  }
});

test("P-D07 provides M3 relations with only used types and one archived", () => {
  const hanh = profileByTitle("Hạnh").profile_id;
  const ongSau = profileByTitle("Ông Sáu").profile_id;
  const benGio = profileByTitle("Bến Gió").profile_id;
  const objects = new Map(workspace.objects.map((row) => [row.object_id, row]));
  const types = new Map(workspace.rel_types.map((row) => [row.type_id, row]));

  // Năm quan hệ của P-D07, thêm hai «nằm trong» và bốn quan hệ gia đình của P-D08 (chỉ hôn nhân có khoảng).
  assert.equal(workspace.rel_relations.length, 11);
  assert.equal(workspace.rel_spans.length, 6);
  const usedTypes = new Set(workspace.rel_relations.map((row) => row.type_id));
  assert.deepEqual(new Set(types.keys()), usedTypes);

  const archived = workspace.rel_relations.filter(
    (row) => objects.get(row.relation_id).lifecycle === "archived",
  );
  const active = workspace.rel_relations.filter(
    (row) => objects.get(row.relation_id).lifecycle === "active",
  );
  assert.equal(active.length, 10);
  assert.equal(archived.length, 1);
  assert.equal(workspace.archive_ops.length, 1);
  assert.equal(workspace.archive_op_items.length, 1);
  assert.equal(
    workspace.archive_ops[0].root_object_id,
    archived[0].relation_id,
  );

  const hanhToSau = active.find(
    (row) =>
      row.source_id === hanh &&
      row.target_id === ongSau &&
      types.get(row.type_id).builtin_code === "respect",
  );
  const sauToHanh = active.find(
    (row) =>
      row.source_id === ongSau &&
      row.target_id === hanh &&
      types.get(row.type_id).builtin_code === "suspect",
  );
  assert.ok(hanhToSau && sauToHanh);
  assert.notEqual(hanhToSau.type_id, sauToHanh.type_id);
  assert.equal(types.get(hanhToSau.type_id).half_edge, 1);
  assert.equal(types.get(sauToHanh.type_id).half_edge, 1);

  const stay = active.find(
    (row) =>
      row.source_id === hanh &&
      row.target_id === benGio &&
      types.get(row.type_id).builtin_code === "stay",
  );
  assert.ok(stay);
  const staySpan = workspace.rel_spans.find(
    (row) => row.relation_id === stay.relation_id,
  );
  assert.equal(staySpan.end_mode, "chapter");
  assert.equal(staySpan.end_chapter_id, firstChapter.chapter_id);

  assert.ok(
    active.some(
      (row) =>
        row.relation_id !== hanhToSau.relation_id &&
        row.relation_id !== sauToHanh.relation_id &&
        row.relation_id !== stay.relation_id &&
        types.get(row.type_id).builtin === 1,
    ),
  );
});

test("P-D07 provides one lunar calendar, seven timed scenes, one end time and a flashback", () => {
  assert.equal(workspace.cal_calendars.length, 1);
  const [calendar] = workspace.cal_calendars;
  assert.equal(calendar.scope_id, story.story_id);
  assert.equal(calendar.template_code, "amduong");
  assert.deepEqual(JSON.parse(calendar.anchor), { t: 0 });
  assert.equal(workspace.cal_levels.length, 5);
  assert.equal(workspace.cal_namings.length, 3);
  assert.equal(workspace.cal_regions.length, 1);
  assert.equal(workspace.cal_regions[0].region_label, "*");
  assert.equal(workspace.cal_world_lines.length, 1);
  assert.equal(workspace.cal_world_lines[0].context_id, story.context_id);
  assert.equal(workspace.cal_world_lines[0].line_kind, "main");
  assert.equal(workspace.cal_world_lines[0].name, null);

  assert.equal(workspace.cal_scene_times.length, 7);
  for (const row of workspace.cal_scene_times) {
    assert.equal(
      row.line_id,
      null,
      `cal_scene_times.line_id must be null for ${row.scene_id}`,
    );
  }
  const orderedScenes = [...workspace.tl_scenes].sort((a, b) =>
    a.plan_sort_key.localeCompare(b.plan_sort_key),
  );
  const timeBySceneId = new Map(
    workspace.cal_scene_times.map((row) => [row.scene_id, row]),
  );
  const missing = orderedScenes.filter(
    (scene) => !timeBySceneId.has(scene.scene_id),
  );
  assert.deepEqual(
    missing.map((scene) => scene.title),
    ["Đèn tắt bên sông"],
  );
  const firstTimedIdx = orderedScenes.findIndex((scene) =>
    timeBySceneId.has(scene.scene_id),
  );
  const missingIdx = orderedScenes.findIndex(
    (scene) => scene.scene_id === missing[0].scene_id,
  );
  assert.equal(firstTimedIdx, 0);
  assert.equal(orderedScenes[0].title, "Đêm trước khi đi");
  assert.ok(
    missingIdx > firstTimedIdx,
    "scene_missing_time target must follow the first timed scene by plan_sort_key",
  );
  const firstTime = timeBySceneId.get(orderedScenes[0].scene_id);
  const secondTime = timeBySceneId.get(orderedScenes[1].scene_id);
  assert.ok(
    firstTime.start_world_min < secondTime.start_world_min,
    "first scene must start earlier than the second scene",
  );
  assert.equal(workspace.review_queue[0].item_kind, "scene_missing_time");
  assert.equal(workspace.review_queue[0].target_id, missing[0].scene_id);
  assert.equal(
    workspace.cal_scene_times.filter((row) => row.end_mark !== null).length,
    1,
  );

  const flashbackIdx = orderedScenes.findIndex(
    (scene) => scene.title === "Chuyện cũ trong quán",
  );
  assert.ok(flashbackIdx > 0);
  const previousScene = orderedScenes[flashbackIdx - 1];
  assert.equal(previousScene.title, "Tiếng còi ngoài cửa biển");
  const flashback = timeBySceneId.get(orderedScenes[flashbackIdx].scene_id);
  const previous = timeBySceneId.get(previousScene.scene_id);
  assert.ok(
    flashback.start_world_min < previous.start_world_min,
    "flashback must start earlier than the preceding scene",
  );
});

test("P-D07 provides two M6 propositions and four turns matching P-M41 rules", () => {
  assert.equal(workspace.prop_propositions.length, 2);
  const open = workspace.prop_propositions.filter(
    (row) => row.status === "open",
  );
  const closed = workspace.prop_propositions.filter(
    (row) => row.status === "closed",
  );
  assert.equal(open.length, 1);
  assert.equal(closed.length, 1);
  assert.equal(
    workspace.prop_answers.filter(
      (row) =>
        row.proposition_id === open[0].proposition_id && row.is_final === 1,
    ).length,
    0,
  );
  assert.equal(
    workspace.prop_answers.filter(
      (row) =>
        row.proposition_id === closed[0].proposition_id && row.is_final === 1,
    ).length,
    1,
  );
  for (const prop of workspace.prop_propositions) {
    assert.ok(
      workspace.prop_participants.some(
        (row) => row.proposition_id === prop.proposition_id,
      ),
    );
  }

  assert.equal(workspace.prop_turns.length, 4);
  assert.deepEqual(
    new Set(workspace.prop_turns.map((row) => row.turn_kind)),
    new Set(["witness", "say", "pretend"]),
  );
  for (const turn of workspace.prop_turns) {
    assert.equal(turn.chapter_id, secondChapter.chapter_id);
    const people = workspace.prop_turn_people.filter(
      (row) => row.turn_id === turn.turn_id,
    );
    const from = people.filter((row) => row.role_code === "from");
    const to = people.filter((row) => row.role_code === "to");
    if (turn.turn_kind === "witness") {
      assert.equal(from.length, 0);
      assert.ok(to.length >= 1);
      assert.ok(to.every((row) => row.reaction_code === null));
      assert.equal(turn.leans_answer_id, null);
      assert.equal(turn.implied_proposition_id, null);
    } else if (turn.turn_kind === "pretend") {
      assert.ok(from.length >= 1);
      assert.ok(to.length >= 1);
      assert.ok(to.every((row) => row.reaction_code === null));
      assert.ok(turn.leans_answer_id !== null);
      assert.equal(turn.implied_proposition_id, null);
    } else if (turn.turn_kind === "say") {
      assert.ok(from.length >= 1);
      assert.ok(to.length >= 1);
      assert.ok(to.every((row) => row.reaction_code !== null));
      assert.ok(turn.leans_answer_id !== null);
    }
  }
});

test("P-D07 provides M7 chapter-bounded facts including undecided and overlapping holders", () => {
  const hanh = profileByTitle("Hạnh").profile_id;
  const ongSau = profileByTitle("Ông Sáu").profile_id;
  const stormLamp = profileByTitle("Đèn bão").profile_id;
  const positionById = new Map(
    workspace.chapters.map(({ chapter_id, position_no }) => [
      chapter_id,
      position_no,
    ]),
  );

  for (const fact of workspace.moc_fact_states) {
    assert.equal(fact.line_id, null);
    assert.equal(fact.removed_utc_ms, null);
    assert.ok(["chapter", "ongoing", "unknown"].includes(fact.start_mode));
    assert.ok(["chapter", "ongoing", "unknown"].includes(fact.end_mode));
    if (fact.start_mode === "chapter") {
      assert.ok(positionById.has(fact.start_chapter_id));
    }
    if (fact.end_mode === "chapter") {
      assert.ok(positionById.has(fact.end_chapter_id));
    }
  }

  const jobs = workspace.moc_fact_states.filter(
    (row) => row.profile_id === ongSau && row.attribute_code === "nghe",
  );
  assert.equal(jobs.length, 2);
  assert.ok(
    jobs.some(
      (row) =>
        row.end_mode === "chapter" &&
        row.end_chapter_id === secondChapter.chapter_id,
    ),
  );
  assert.ok(
    jobs.some(
      (row) =>
        row.start_mode === "chapter" &&
        row.start_chapter_id === secondChapter.chapter_id,
    ),
  );

  const residence = workspace.moc_fact_states.filter(
    (row) => row.profile_id === hanh && row.attribute_code === "dang_o",
  );
  assert.ok(
    residence.some(
      (row) =>
        row.start_chapter_id === secondChapter.chapter_id &&
        JSON.parse(row.value) === null,
    ),
  );

  const holders = workspace.moc_fact_states.filter(
    (row) => row.profile_id === stormLamp && row.attribute_code === "nguoi_giu",
  );
  assert.equal(holders.length, 2);
  assert.notEqual(holders[0].value, holders[1].value);
  const covering = holders.filter((fact) =>
    factCoversChapter(fact, secondChapter.position_no, positionById),
  );
  assert.equal(covering.length, 2);
});
