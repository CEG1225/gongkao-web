#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""把 GongkaoNaoku 的 kaogong.db 转成静态网站用的 JSON 分片 + 图片目录。

用法:
    python3 scripts/build_data.py [--db /path/to/kaogong.db] [--img /path/to/90-图片]

产出（都在项目根目录下）:
    data/meta.json                总览统计
    data/modules/<slug>.json      每个模块的题目索引（筛选/搜索用，不含正文）
    data/q/<slug>/<block>.json    每 100 题一块的完整题目（按需加载）
    images/...                    题目配图（只复制被引用到的文件）
"""
import argparse
import json
import os
import re
import shutil
import sqlite3
from datetime import datetime, timezone, timedelta

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, "data")
IMG_OUT = os.path.join(ROOT, "images")

SLUGS = {
    "判断推理": "panduan",
    "言语理解与表达": "yanyu",
    "常识判断": "changshi",
    "数量关系": "shuliang",
    "资料分析": "ziliao",
    "政治理论": "zhengzhi",
}
ORDER = ["changshi", "zhengzhi", "yanyu", "shuliang", "panduan", "ziliao"]
BLOCK = 100

IMG_RE = re.compile(r'/90-图片/[^"\'\s<>()\\,]+')
# 页面里把 /90-图片/ 前缀换成本站路径
PATCHES = [
    ('/90-图片/题目图/', 'images/timu/'),
    ('/90-图片/公式图/', 'images/gongshi/'),
    ('/90-图片/__missing__.webp', 'images/missing.webp'),
]

FIELDS = ("qid", "module", "category", "kadian", "region", "year", "paper",
          "stem", "options", "answer", "analysis", "material", "material_ref",
          "fastest", "pitfalls", "mother", "ask_model", "reasoning", "doubt",
          "has_image", "img_refs", "freq", "qtype")

STRIP_TAGS = re.compile(r"<[^>]+>")
WS = re.compile(r"\s+")


def small_text(html, n=110):
    if not html:
        return ""
    t = WS.sub(" ", STRIP_TAGS.sub("", html)).strip()
    return t[:n]


def patch_paths(s):
    """把题目 HTML 里的图片路径改成站内路径。"""
    if not s or "/90-图片/" not in s:
        return s
    for a, b in PATCHES:
        s = s.replace(a, b)
    return s


def load_questions(db):
    con = sqlite3.connect(db)
    con.row_factory = sqlite3.Row
    rows = con.execute("select %s from questions" % ",".join(FIELDS)).fetchall()
    con.close()
    return [dict(r) for r in rows]


def build(db, img_dir):
    if os.path.isdir(DATA):
        shutil.rmtree(DATA)
    os.makedirs(os.path.join(DATA, "modules"))
    os.makedirs(os.path.join(DATA, "q"))
    if os.path.isdir(IMG_OUT):
        shutil.rmtree(IMG_OUT)

    rows = load_questions(db)
    print("questions:", len(rows))

    refs = set()
    for r in rows:
        for k in ("stem", "options", "material", "analysis", "img_refs"):
            v = r.get(k)
            if v and "/90-图片/" in v:
                refs.update(IMG_RE.findall(v))

    # 图片：只复制被引用且存在的文件（目录改成 ASCII 名，避免 URL 编码问题）
    copy_map = (("题目图/", "timu/"), ("公式图/", "gongshi/"))
    copied = 0
    for ref in sorted(refs):
        rel = ref.split("/90-图片/", 1)[1]
        for a, b in copy_map:
            if rel.startswith(a):
                rel = b + rel[len(a):]
                break
        src_name = ref.split("/90-图片/", 1)[1]
        src = os.path.join(img_dir, src_name)
        if not os.path.exists(src):
            continue
        dst = os.path.join(IMG_OUT, rel)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.copy2(src, dst)
        copied += 1
    print("images referenced:", len(refs), "copied:", copied)

    by_mod = {}
    for r in rows:
        by_mod.setdefault(r["module"] or "未分类", []).append(r)

    modules_meta = []
    total_blocks = 0
    for mod in sorted(by_mod, key=lambda m: ORDER.index(SLUGS.get(m, "zzz")) if m in SLUGS else 99):
        slug = SLUGS.get(mod, "other")
        items = by_mod[mod]
        # 年份新→旧，同卷相邻，便于成组出题
        items.sort(key=lambda r: (-int(r["year"] or 0), r["paper"] or "", r["qid"]))
        os.makedirs(os.path.join(DATA, "q", slug), exist_ok=True)
        index = []
        cats = {}
        for i, r in enumerate(items):
            b = i // BLOCK
            if i % BLOCK == 0:
                # 写上一块
                pass
            index.append({
                "q": str(r["qid"]),
                "c": r["category"] or "",
                "y": r["year"] or "",
                "r": r["region"] or "",
                "b": b,
                "i": i % BLOCK,
                "t": small_text(r["stem"]),
                "img": 1 if r["has_image"] else 0,
                "d": 1 if (r["doubt"] or "").strip() else 0,
            })
            cats[r["category"] or "未分类"] = cats.get(r["category"] or "未分类", 0) + 1
        # 写题块
        for b in range(0, (len(items) + BLOCK - 1) // BLOCK):
            chunk = []
            for r in items[b * BLOCK:(b + 1) * BLOCK]:
                opts = r["options"] or "[]"
                try:
                    opts = json.loads(opts)
                except Exception:
                    opts = []
                chunk.append({
                    "q": str(r["qid"]),
                    "module": r["module"],
                    "category": r["category"] or "",
                    "kadian": r["kadian"] or "",
                    "region": r["region"] or "",
                    "year": r["year"] or "",
                    "paper": r["paper"] or "",
                    "stem": patch_paths(r["stem"] or ""),
                    "options": [{"key": o.get("key") or o.get("label") or "",
                                 "html": patch_paths(o.get("html") or o.get("label") or "")}
                                for o in opts],
                    "answer": r["answer"] or "",
                    "analysis": patch_paths(r["analysis"] or ""),
                    "material": patch_paths(r["material"] or ""),
                    "material_ref": r["material_ref"] or "",
                    "fastest": patch_paths(r["fastest"] or ""),
                    "pitfalls": patch_paths(r["pitfalls"] or ""),
                    "mother": patch_paths(r["mother"] or ""),
                    "ask_model": patch_paths(r["ask_model"] or ""),
                    "reasoning": patch_paths(r["reasoning"] or ""),
                    "doubt": (r["doubt"] or "").strip(),
                    "freq": r["freq"] or 0,
                })
            with open(os.path.join(DATA, "q", slug, "%d.json" % b), "w", encoding="utf-8") as f:
                json.dump(chunk, f, ensure_ascii=False, separators=(",", ":"))
            total_blocks += 1

        index.sort(key=lambda x: (-int(x["y"] or 0), x["c"]))
        with open(os.path.join(DATA, "modules", slug + ".json"), "w", encoding="utf-8") as f:
            json.dump({"module": mod, "slug": slug, "count": len(items),
                       "blocks": (len(items) + BLOCK - 1) // BLOCK,
                       "categories": [{"name": k, "count": v} for k, v in
                                      sorted(cats.items(), key=lambda kv: -kv[1])],
                       "items": index}, f, ensure_ascii=False, separators=(",", ":"))
        modules_meta.append({
            "name": mod, "slug": slug, "count": len(items),
            "blocks": (len(items) + BLOCK - 1) // BLOCK,
            "categories": [{"name": k, "count": v} for k, v in
                           sorted(cats.items(), key=lambda kv: -kv[1])],
        })
        print("  %s: %d items, %d blocks" % (mod, len(items), (len(items) + BLOCK - 1) // BLOCK))

    all_years = sorted({str(r["year"]) for r in rows if r["year"]})
    all_regions = sorted({r["region"] for r in rows if r["region"]})
    all_papers = len({r["paper"] for r in rows if r["paper"]})
    meta = {
        "generated": datetime.now(timezone(timedelta(hours=8))).strftime("%Y-%m-%d %H:%M"),
        "total": len(rows),
        "papers": all_papers,
        "blocks": total_blocks,
        "modules": sorted(modules_meta, key=lambda m: ORDER.index(m["slug"])),
        "years": all_years,
        "regions": all_regions,
        "source": "GongkaoNaoku / ERRRC xingcezhenti（仅限个人学习）",
    }
    with open(os.path.join(DATA, "meta.json"), "w", encoding="utf-8") as f:
        json.dump(meta, f, ensure_ascii=False, indent=1)

    size = sum(os.path.getsize(os.path.join(dp, fn))
               for dp, _, fns in os.walk(DATA) for fn in fns)
    print("data size: %.1f MB, blocks: %d" % (size / 1048576, total_blocks))


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--db", default="/root/projects/sd-zhi-ce/vendor/GongkaoNaoku/kaogong.db")
    ap.add_argument("--img", default="/root/projects/sd-zhi-ce/vendor/GongkaoNaoku/90-图片")
    a = ap.parse_args()
    build(a.db, a.img)
