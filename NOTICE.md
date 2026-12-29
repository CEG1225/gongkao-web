# 来源与版权说明（NOTICE）

## 代码

`index.html`、`css/`、`js/`、`scripts/` 下的本站自写代码，遵循仓库根目录的 `LICENSE`（MIT）。

## 题库数据（data/、images/）

- 原始来源：开源项目 **GongkaoNaoku**（https://github.com/jangviktor-web/GongkaoNaoku），
  其原题与整理来自 **ERRRC/xingcezhenti**（https://github.com/ERRRC/xingcezhenti）。
- 内容包含：题干、选项、答案、解析、考点标注与配图（2008–2026 年行测真题，27,506 题）。
- **版权归原作者及原题库平台所有。仅供个人学习备考使用，禁止商业使用与二次分发。**
- `scripts/build_data.py` 只是把 `kaogong.db` 原有字段重新切分为 JSON 分片并复制被引用的图片，
  未改变题目本身；结构化深度标注（最快解法 / 易错坑 / 母题 / 审题路径）来自上游整理。

## 招考公告（data/announcements.json）

- 由 `scripts/fetch_news.py` 从以下官方站点公开页面抓取标题、日期与链接，仅做聚合索引：
  - 潍坊市人社局（通知公告 / 考试鉴定）
  - 灯塔·潍坊党建在线（录用公务员）
  - 潍坊市卫健委、潍坊市教育局
  - 山东省人社厅（通知公告）
- 抓取不复制正文，点击跳转官网原文；一切信息以官网发布为准。
