#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""抓取潍坊/山东的公务员·事业编招考公告，生成 data/announcements.json。

数据源与过滤规则沿用 ~/.hermes/scripts/weifang-zhaokao/fetch.py（官方站服务端渲染列表页）。
用法: python3 scripts/fetch_news.py
"""
import json
import os
import re
import sys
import time
from datetime import datetime, timedelta, timezone
from html import unescape
from urllib.parse import urljoin

import requests
requests.packages.urllib3.disable_warnings()

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "data", "announcements.json")
UA = ("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
      "(KHTML, like Gecko) Chrome/124.0 Safari/537.36")

SOURCES = [
    ("潍坊市人社局·通知公告", "http://rsj.weifang.gov.cn/rsjzxzx/rsjtzgg/", r""),
    ("潍坊市人社局·考试鉴定", "http://rsj.weifang.gov.cn/fwdt/ksjd/", r""),
    ("灯塔·潍坊党建在线·录用公务员", "http://www.wfzzb.cn/html/gwy/list1.html", r""),
    ("潍坊市卫健委", "http://wsjkw.weifang.gov.cn/", r""),
    ("潍坊市教育局", "http://jyj.weifang.gov.cn/", r""),
    ("山东省人社厅·通知公告", "http://hrss.shandong.gov.cn/channels/ch00330/",
     r"(事业单位|考试录用公务员|公务员招录|省属事业单位)"),
]

INCLUDE = re.compile(r"(招聘|招录|考试录用|选调|遴选|公开选聘|人才引进|招考)")
WANT = re.compile(r"(公告|简章|职位表|报考指南|补充录用|招考简章)")
EXCLUDE = re.compile(
    r"(拟聘用|拟录用|公示|成绩|名单|入围|体检|考察|递补|核减|取消|调整|结果|"
    r"分数线|打印|缴费|报名入口|准考证|考点|考场|面试|笔试|资格复审|资格审查|"
    r"聘任制|劳务派遣|编外|合同制|公益性岗位|职业技能|专业技术资格|职称|"
    r"人事考试计划|考区安排|稳岗|返还|补贴|采购|决算|预算|评选|评审)")

# 官方入口（页面「关注官方」区使用）
PORTALS = [
    ("潍坊市人社局", "http://rsj.weifang.gov.cn/"),
    ("灯塔·潍坊党建在线", "http://www.wfzzb.cn/"),
    ("山东省人社厅", "http://hrss.shandong.gov.cn/"),
    ("山东省人事考试信息网", "http://hrss.shandong.gov.cn/rsks/"),
    ("国家公务员局", "http://www.scs.gov.cn/"),
]


def fetch(url, attempts=3):
    last = None
    for i in range(attempts):
        try:
            s = requests.Session()
            s.trust_env = False  # 本机 env 代理会造成握手/断连假故障
            # 政府站证书链普遍不全，verify=False 是读取公开公告页的既定做法（仅 GET 公开页面）
            r = s.get(url, headers={"User-Agent": UA}, timeout=25, verify=False)
            r.raise_for_status()
            r.encoding = r.apparent_encoding or "utf-8"
            return r.text
        except Exception as e:  # noqa: BLE001
            last = e
            time.sleep(2 + 2 * i)
    raise last


def parse_items(html, base_url):
    items = []
    blocks = re.findall(r"<li[^>]*>(.*?)</li>", html, re.S | re.I)
    if not blocks:
        blocks = html.split("<a ")[1:]
    for blk in blocks:
        m = re.search(r'<a[^>]+href=["\']([^"\']+)["\'][^>]*>(.*?)</a>', blk, re.S)
        if not m:
            continue
        href, raw_title = m.group(1), m.group(2)
        title = re.sub(r"<[^>]+>", "", raw_title)
        title = unescape(re.sub(r"\s+", " ", title)).strip()
        if len(title) < 6:
            continue
        tail = blk[m.end():] if m.end() <= len(blk) else ""
        dm = re.search(r"(20\d{2})[-年./](\d{1,2})[-月./](\d{1,2})", tail[:200])
        date = "%s-%02d-%02d" % (dm.group(1), int(dm.group(2)), int(dm.group(3))) if dm else ""
        if href.startswith(("javascript:", "mailto:", "#")):
            continue
        items.append((title, urljoin(base_url, href), date))
    return items


def matched(title, extra_req):
    if not (INCLUDE.search(title) and WANT.search(title)):
        return False
    if EXCLUDE.search(title):
        return False
    if extra_req and not re.search(extra_req, title):
        return False
    return True


def main():
    found = {}
    warnings = []
    for name, url, extra in SOURCES:
        try:
            html = fetch(url)
        except Exception as e:  # noqa: BLE001
            warnings.append("%s: %s: %s" % (name, type(e).__name__, str(e)[:80]))
            continue
        for title, link, date in parse_items(html, url):
            if matched(title, extra):
                found.setdefault(link, {"title": title, "url": link, "date": date,
                                        "source": name})
        time.sleep(0.3)

    items = sorted(found.values(), key=lambda x: (x["date"] or "", x["title"]), reverse=True)
    out = {
        "fetched_at": datetime.now(timezone(timedelta(hours=8))).strftime("%Y-%m-%d %H:%M"),
        "count": len(items),
        "warnings": warnings,
        "portals": [{"name": n, "url": u} for n, u in PORTALS],
        "items": items,
    }
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    print("fetched %d announcements, %d warnings" % (len(items), len(warnings)))
    for w in warnings:
        print("  [warn]", w)
    for it in items[:12]:
        print(" ", it["date"] or "----", "|", it["source"], "|", it["title"][:50])


if __name__ == "__main__":
    main()
