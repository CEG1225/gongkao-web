# 公考栈 · 行测题库与招考资讯

一个纯静态的公考（公务员 / 事业单位）网站：**27,506 道行测真题**在线练习 + 潍坊 / 山东招考公告聚合。
无后端、无构建、无外部依赖，直接部署在 GitHub Pages 上。

**在线访问：** https://ceg1225.github.io/gongkao-web/

![首页截图](docs/screenshot-home.png)

## 功能

- **题库练习**：按 模块 / 题型 / 年份 / 地区 筛题，随机或按年份顺序抽题；答完立即判分，
  给出答案、解析、⚡最快解法、⚠易错坑、🧩母题口诀、🧭审题路径与考点。
- **资料分析材料**：按组共用的材料自动置顶展示；图形推理 / 公式图配图全部本地化。
- **错题本 / 收藏**：答错自动收进错题本（答对自动移出），可单题复练；数据存在浏览器 `localStorage`，不上传。
- **招考资讯**：抓取潍坊市人社局、灯塔·潍坊党建在线（录用公务员）、潍坊卫健委 / 教育局、山东省人社厅的
  招考公告与简章，附官方入口链接。
- **快捷键**：`A/B/C/D` 选择，`Enter` 提交 / 下一题。
- **深浅色自适应** + 移动端适配。

## 题库构成

| 模块 | 题量 | 模块 | 题量 |
| --- | ---: | --- | ---: |
| 判断推理 | 7,749 | 言语理解与表达 | 6,957 |
| 常识判断 | 4,844 | 资料分析 | 3,649 |
| 数量关系 | 3,223 | 政治理论 | 1,084 |
| **合计** | **27,506 题 / 506 套卷 / 2008–2026** | | |

## 目录结构

```
index.html            单页入口（hash 路由：#/  #/practice  #/news  #/wrong  #/fav  #/about）
css/style.css         样式（含深色模式与响应式）
js/app.js             前端逻辑（原生 JS，无依赖）
scripts/build_data.py 把 kaogong.db 转成 JSON 分片 + 复制被引用的配图
scripts/fetch_news.py 抓取招考公告 → data/announcements.json
data/                 生成产物：meta.json / modules/<slug>.json 索引 / q/<slug>/<block>.json 题目分片 / announcements.json
images/               题目配图（timu/ 题目图、gongshi/ 公式图）
```

数据是**按需加载**的：先读 `data/meta.json` 和模块索引做筛选，答题时再按 100 题一块拉取完整题目，
图片也是用到才加载——所以不用一次下载 100MB。

## 本地运行

```bash
python3 -m http.server 8000
# 浏览器打开 http://127.0.0.1:8000/
```

（必须用 http 服务，不能 `file://` 直接打开——浏览器不允许 fetch 本地 JSON。）

## 重新生成数据

仓库已自带生成好的 `data/` 与 `images/`。如果要更新题库：

```bash
# 1. 取题库（来源项目，稀疏克隆只需 kaogong.db 分卷 + 90-图片）
git clone --depth 1 --filter=blob:none --no-checkout --sparse https://github.com/jangviktor-web/GongkaoNaoku.git
cd GongkaoNaoku && git sparse-checkout set kaogong.db.part-00 kaogong.db.part-01 kaogong.db.part-02 kaogong.db.part-03 kaogong.db.part-04 90-图片 assemble_db.py && git checkout
python3 assemble_db.py     # 合并出 kaogong.db（约 148MB）

# 2. 生成网站数据（回到本项目目录）
python3 scripts/build_data.py --db /path/to/kaogong.db --img /path/to/90-图片
```

更新公告：

```bash
python3 scripts/fetch_news.py
```

## 部署到 GitHub Pages

仓库根目录即站点根目录，`.nojekyll` 已就位（避免 Jekyll 处理几万个图片文件）。
在仓库 **Settings → Pages** 选择 `main` 分支 `/（root）` 即可；本仓库已开启。

## 数据来源与版权

- 题库（题干、选项、答案、解析、配图）来自开源项目 [GongkaoNaoku](https://github.com/jangviktor-web/GongkaoNaoku)，
  其原题与整理来自 [ERRRC/xingcezhenti](https://github.com/ERRRC/xingcezhenti)。
  题目与配图版权归原作者及原题库平台所有，**仅供个人学习备考，请勿商用或二次分发**（详见 `NOTICE.md`）。
- 招考公告由脚本抓取自各官方网站，只做标题级聚合并附原文链接，一切以官网原文为准。
- 本站自写代码（`index.html`、`css/`、`js/`、`scripts/`）以 MIT 许可开源（见 `LICENSE`）。

## 免责声明

本项目为个人学习用途的静态站点，与任何考试机构无关。题目答案与解析来自第三方整理，可能存在错漏
（标了「疑点」的题已在筛选里默认排除）；公告信息请以官方发布为准。
