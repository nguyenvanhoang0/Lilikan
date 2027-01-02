// Sinh bởi tools/gen_ts.py. Không sửa tay.
// docs/phat-trien/sqlite/danh_muc_ma.toml · SHA-256 7cc4fc44fe9fd6ab34120c1a99165b2c9382f23478bb92a1d9791d45d93d121b

export const TOOL_CATALOG = {
  "modules": [
    {
      "id": "m01_idea",
      "requires": [],
      "features": [
        {
          "key": "idea.quick",
          "level": "basic",
          "name": "Ghi nhanh, gắn thẻ"
        },
        {
          "key": "idea.review",
          "level": "adv",
          "name": "Duyệt nhanh, vòng đời"
        }
      ]
    },
    {
      "id": "m02_wiki",
      "requires": [],
      "features": [
        {
          "key": "wiki.prof",
          "level": "basic",
          "name": "Hồ sơ, mục chọn theo nhãn, hồ sơ Dùng chung"
        },
        {
          "key": "wiki.cite",
          "level": "basic",
          "name": "Nguồn tư liệu, trích dẫn",
          "missing": true
        },
        {
          "key": "wiki.canon",
          "level": "adv",
          "name": "Canon nguồn",
          "missing": true
        }
      ]
    },
    {
      "id": "m03_rel",
      "requires": [
        "m02_wiki"
      ],
      "features": [
        {
          "key": "wiki.rel",
          "level": "basic",
          "name": "Quan hệ trực tiếp, gia phả"
        },
        {
          "key": "wiki.relx",
          "level": "adv",
          "name": "Quan hệ nâng cao",
          "missing": true
        },
        {
          "key": "wiki.place",
          "level": "adv",
          "name": "Nơi chốn: cai quản, đường đi",
          "missing": true
        },
        {
          "key": "wiki.stat",
          "level": "basic",
          "name": "Hệ cấp bậc, cây kỹ năng, chỉ số"
        }
      ]
    },
    {
      "id": "m04_tl",
      "requires": [],
      "features": [
        {
          "key": "tl.lin",
          "level": "basic",
          "name": "Cảnh theo Chương, Arc"
        },
        {
          "key": "tl.multi",
          "level": "adv",
          "name": "Làn góc nhìn, đa tuyến",
          "missing": true
        },
        {
          "key": "tl.series",
          "level": "adv",
          "name": "Xuyên Quyển, phân bổ",
          "missing": true
        },
        {
          "key": "search.scene",
          "level": "adv",
          "name": "Tìm cảnh",
          "missing": true
        }
      ]
    },
    {
      "id": "m05_cal",
      "requires": [
        "m04_tl"
      ],
      "features": [
        {
          "key": "tl.world",
          "level": "basic",
          "name": "Thời gian thế giới, hồi tưởng"
        },
        {
          "key": "tl.cal",
          "level": "basic",
          "name": "Lịch hư cấu"
        },
        {
          "key": "tl.calx",
          "level": "adv",
          "name": "Nhiều lịch, sự kiện lặp",
          "missing": true
        },
        {
          "key": "tl.warp",
          "level": "adv",
          "name": "Thời gian đặc biệt",
          "missing": true
        }
      ]
    },
    {
      "id": "m06_prop",
      "requires": [
        "m02_wiki"
      ],
      "features": [
        {
          "key": "wiki.prop",
          "level": "basic",
          "name": "Mệnh đề, lượt, đáp án"
        }
      ]
    },
    {
      "id": "m07_moc",
      "requires": [
        "m02_wiki",
        "m04_tl"
      ],
      "features": [
        {
          "key": "wiki.time",
          "level": "basic",
          "name": "Hồ sơ tại Chương N"
        },
        {
          "key": "moc.know",
          "level": "adv",
          "name": "Ai biết, ai tin sai",
          "missing": true
        },
        {
          "key": "tl.clue",
          "level": "adv",
          "name": "Manh mối và trình tự tiết lộ",
          "missing": true
        },
        {
          "key": "search.state",
          "level": "adv",
          "name": "Tìm trạng thái theo mốc",
          "missing": true
        }
      ]
    },
    {
      "id": "m08_journey",
      "requires": [],
      "features": [
        {
          "key": "jour.goal",
          "level": "basic",
          "name": "Mục tiêu, phiên viết"
        }
      ]
    },
    {
      "id": "m09_pub",
      "requires": [],
      "features": [
        {
          "key": "lib.pub",
          "level": "basic",
          "name": "Tiến độ và lần đăng"
        },
        {
          "key": "jour.sched",
          "level": "adv",
          "name": "Lịch đăng",
          "missing": true
        }
      ]
    },
    {
      "id": "m10_tr",
      "requires": [],
      "features": [
        {
          "key": "lang.pair",
          "level": "basic",
          "name": "Bản dịch song song"
        },
        {
          "key": "lang.term",
          "level": "adv",
          "name": "Thuật ngữ, tên đa ngôn ngữ"
        }
      ]
    }
  ],
  "bases": [
    {
      "key": "free",
      "name": "Viết tự do",
      "features": [
        "idea.quick",
        "idea.review"
      ]
    },
    {
      "key": "mix",
      "name": "Kết hợp",
      "features": [
        "idea.quick",
        "idea.review",
        "wiki.prof",
        "wiki.rel",
        "wiki.stat",
        "tl.lin"
      ]
    },
    {
      "key": "plan",
      "name": "Lập kế hoạch",
      "features": [
        "idea.quick",
        "idea.review",
        "wiki.prof",
        "wiki.time",
        "wiki.rel",
        "wiki.stat",
        "wiki.relx",
        "tl.lin",
        "tl.world",
        "tl.multi",
        "tl.cal"
      ]
    },
    {
      "key": "none",
      "name": "Tự chọn từ đầu",
      "features": []
    }
  ],
  "packs": [
    {
      "key": "fan",
      "name": "Huyền huyễn, Fantasy, Khoa học viễn tưởng",
      "features": [
        "wiki.prof",
        "wiki.time",
        "wiki.rel",
        "wiki.stat",
        "wiki.place",
        "tl.lin",
        "tl.world",
        "tl.cal",
        "search.state"
      ],
      "group": "genre"
    },
    {
      "key": "tien",
      "name": "Tiên hiệp, Tu chân, Võ hiệp",
      "features": [
        "wiki.prof",
        "wiki.time",
        "wiki.stat",
        "wiki.rel",
        "wiki.relx",
        "tl.lin",
        "tl.world",
        "tl.cal",
        "tl.warp",
        "search.state"
      ],
      "group": "genre"
    },
    {
      "key": "mys",
      "name": "Trinh thám, Bí ẩn, Kinh dị",
      "features": [
        "wiki.prof",
        "wiki.prop",
        "wiki.time",
        "moc.know",
        "wiki.rel",
        "wiki.stat",
        "wiki.relx",
        "tl.lin",
        "tl.world",
        "tl.cal",
        "tl.clue",
        "search.scene"
      ],
      "group": "genre"
    },
    {
      "key": "rom",
      "name": "Ngôn tình, Tình cảm",
      "features": [
        "wiki.prof",
        "wiki.time",
        "wiki.rel",
        "wiki.stat",
        "moc.know",
        "tl.lin"
      ],
      "group": "genre"
    },
    {
      "key": "rpg",
      "name": "LitRPG, Hệ thống, Game",
      "features": [
        "wiki.prof",
        "wiki.time",
        "wiki.stat",
        "wiki.rel",
        "wiki.relx",
        "tl.lin",
        "search.state"
      ],
      "group": "genre"
    },
    {
      "key": "his",
      "name": "Lịch sử, Dã sử",
      "features": [
        "wiki.prof",
        "wiki.cite",
        "wiki.rel",
        "wiki.stat",
        "tl.lin",
        "tl.world",
        "tl.cal",
        "tl.calx"
      ],
      "group": "genre"
    },
    {
      "key": "fanf",
      "name": "Đồng nhân, Fanfiction",
      "features": [
        "wiki.prof",
        "wiki.canon",
        "tl.lin",
        "tl.world",
        "tl.cal"
      ],
      "group": "genre"
    },
    {
      "key": "life",
      "name": "Đời thường, Hiện đại, Học đường",
      "features": [
        "wiki.prof",
        "jour.goal"
      ],
      "group": "genre"
    },
    {
      "key": "pov",
      "name": "Đa tuyến, Đa góc nhìn, Phi tuyến",
      "features": [
        "tl.lin",
        "tl.world",
        "tl.cal",
        "tl.multi",
        "ed.multi",
        "search.scene"
      ],
      "group": "form"
    },
    {
      "key": "series",
      "name": "Series nhiều Quyển",
      "features": [
        "wiki.prof",
        "wiki.canon",
        "tl.lin",
        "tl.series"
      ],
      "group": "form"
    },
    {
      "key": "short",
      "name": "Truyện ngắn, Tản văn",
      "features": [],
      "group": "form"
    },
    {
      "key": "serial",
      "name": "Đăng kỳ, Web novel",
      "features": [
        "lib.pub",
        "jour.goal",
        "jour.sched"
      ],
      "group": "pub"
    },
    {
      "key": "trans",
      "name": "Dịch, Song ngữ",
      "features": [
        "lang.pair",
        "lang.term",
        "wiki.prof"
      ],
      "group": "pub"
    }
  ],
  "packGroups": [
    {
      "key": "genre",
      "name": "Thể loại"
    },
    {
      "key": "form",
      "name": "Cấu trúc, quy mô"
    },
    {
      "key": "pub",
      "name": "Phát hành, ngôn ngữ"
    }
  ],
  "newStoryBase": "mix"
} as const;
