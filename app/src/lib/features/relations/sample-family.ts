// Phần gia đình của bộ mẫu (phiếu P-E64): bốn người thêm vào, cây 80 người, và xưng hô tính sẵn nhìn từ Hạnh.
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { Gender, Kin } from "./family";
import {
  chapterBound,
  openBound,
  type ProfileItem,
  type Relation,
  type Span,
} from "./relations";
import { sampleTypeId } from "./sample-types";

export const BIRTH = "ruột";
export const ADOPTED = "nuôi";
const TREE_SIZE = 80;

function profileOf(title: string): string {
  return (
    SAMPLE_WORKSPACE.wiki_profiles.find((profile) => profile.title === title)
      ?.profile_id ?? ""
  );
}

export function typeOf(code: string): string {
  return (
    SAMPLE_WORKSPACE.rel_types.find(({ builtin_code }) => builtin_code === code)
      ?.type_id ?? sampleTypeId(code)
  );
}

function relationOf(type: string, source: string, target: string): string {
  const typeId = typeOf(type);
  return (
    SAMPLE_WORKSPACE.rel_relations.find(
      ({ type_id, source_id, target_id }) =>
        type_id === typeId && source_id === source && target_id === target,
    )?.relation_id ?? ""
  );
}

const hanh = profileOf("Hạnh");
const father = profileOf("Cha Hạnh");
const mother = profileOf("Mẹ Hạnh");
const elder = profileOf("Ông Sáu");

const person = (key: string, title: string): ProfileItem => ({
  profile_id: `sample-profile-${key}`,
  title,
  type_code: "character",
});

const uncle = person("uncle", "Tám Lành");
const uncleWife = person("uncle-wife", "Út Mận");
const guest = person("guest", "Hai Đước");
const aunt = person("aunt", "Bà Tư");

export const FAMILY_PEOPLE: readonly ProfileItem[] = [
  uncle,
  uncleWife,
  guest,
  aunt,
];

// Người chưa ghi giới tính trong bộ mẫu.
export const NO_GENDER = aunt.profile_id;

function relation(
  key: string,
  code: string,
  source_id: string,
  target_id: string,
  variant: string | null = null,
  spans: readonly Span[] = [],
): Relation {
  return {
    relation_id: `sample-relation-${key}`,
    type_id: typeOf(code),
    source_id,
    target_id,
    variant,
    spans,
  };
}

export function familyRelations(
  flood: string,
  bridge: string,
): readonly Relation[] {
  return [
    relation("uncle", "parent", elder, uncle.profile_id, BIRTH),
    relation("aunt", "parent", elder, aunt.profile_id, BIRTH),
    relation(
      "uncle-wife",
      "spouse",
      uncle.profile_id,
      uncleWife.profile_id,
      null,
      [
        {
          id: "sample-span-uncle-wife",
          start: chapterBound(bridge),
          end: openBound("ongoing"),
        },
      ],
    ),
    relation("guest", "stay", guest.profile_id, profileOf("Bến Gió"), null, [
      {
        id: "sample-span-guest",
        start: openBound("unknown"),
        end: chapterBound(flood),
      },
    ]),
  ];
}

function kin(
  profile_id: string,
  via: readonly string[],
  terms: readonly string[],
  more: Partial<Kin> = {},
): Kin {
  return {
    viewer_id: hanh,
    profile_id,
    terms,
    path: [],
    adopted: false,
    missing: null,
    via,
    ...more,
  };
}

const AUNT_TERMS: Readonly<Record<Gender, readonly string[]>> = {
  male: ["senior_aunt_or_uncle", "paternal_uncle_younger"],
  female: ["senior_aunt_or_uncle", "paternal_aunt_younger"],
};

// Ba kết quả của Bà Tư theo giới tính đang ghi: chưa ghi, nam, nữ.
export function familyKin(gender: Gender | null): readonly Kin[] {
  const byFather = relationOf("parent", father, hanh);
  const up = [byFather, relationOf("parent", elder, father)];
  return [
    kin(father, [byFather], ["father"]),
    kin(mother, [relationOf("parent", mother, hanh)], ["mother"]),
    kin(elder, up, ["paternal_grandfather"], { adopted: true }),
    kin(
      uncle.profile_id,
      [...up, "sample-relation-uncle"],
      ["senior_aunt_or_uncle", "paternal_uncle_younger"],
      { adopted: true, missing: "age" },
    ),
    kin(
      uncleWife.profile_id,
      [...up, "sample-relation-uncle", "sample-relation-uncle-wife"],
      ["senior_aunt_or_uncle", "younger_uncles_wife"],
      { adopted: true, missing: "age" },
    ),
    kin(
      aunt.profile_id,
      [...up, "sample-relation-aunt"],
      gender
        ? AUNT_TERMS[gender]
        : [
            "senior_aunt_or_uncle",
            "paternal_uncle_younger",
            "paternal_aunt_younger",
          ],
      { adopted: true, missing: gender ? "age" : "gender", gender },
    ),
  ];
}

// Cây 80 người của tình huống `many`: người làng 1 và 2 là cha, mẹ của Hạnh, phần còn lại nối qua hai người đó.
// `village(n)` là ID của người làng thứ n.
export function manyFamily(
  center: string,
  village: (no: number) => string,
): { readonly relations: readonly Relation[]; readonly kin: readonly Kin[] } {
  const parents = [1, 2].map((no) =>
    relation(`many-${no}`, "parent", village(no), center, BIRTH),
  );
  const born = (parent: number, child: number) =>
    relation(
      `family-${parent}-${child}`,
      "parent",
      village(parent),
      village(child),
      BIRTH,
    );
  const wed = (one: number, two: number) =>
    relation(`wed-${one}-${two}`, "spouse", village(one), village(two));
  const relations = [
    ...parents,
    wed(1, 2),
    born(3, 1),
    born(4, 1),
    wed(3, 4),
    born(5, 3),
    born(6, 3),
    wed(5, 6),
    born(7, 2),
    born(8, 2),
    wed(7, 8),
  ];
  // Còn lại: anh chị em của cha và của mẹ, mỗi người có vợ hoặc chồng và một con.
  for (let no = 9, side = 3; no < TREE_SIZE; no += 3, side = 10 - side) {
    relations.push(born(side, no));
    if (no + 1 < TREE_SIZE) relations.push(wed(no, no + 1));
    if (no + 2 < TREE_SIZE) relations.push(born(no, no + 2));
  }
  const up = ["sample-relation-many-1", "sample-relation-family-3-1"];
  const viewed = (item: Kin): Kin => ({ ...item, viewer_id: center });
  return {
    relations,
    kin: [
      kin(village(1), ["sample-relation-many-1"], ["father"]),
      kin(village(2), ["sample-relation-many-2"], ["mother"]),
      kin(village(3), up, ["paternal_grandfather"]),
      kin(village(5), [...up, "sample-relation-family-5-3"], [], {
        path: ["father", "paternal_grandfather"],
      }),
      kin(village(6), [...up, "sample-relation-family-6-3"], [], {
        path: ["mother", "paternal_grandfather"],
      }),
    ].map(viewed),
  };
}
