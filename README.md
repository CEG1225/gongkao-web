# 公考栈 · 行测题库 · 每日一卷 · AI 讲题

公考（公务员 / 事业单位）学习站，包含三块能力：

1. **题库练习**：27,506 道行测真题（506 套卷、2008–2026）按模块 / 题型 / 年份 / 地区筛题，
   答完判分，给出解析、⚡最快解法、⚠易错坑、🧩母题、🧭审题路径；错题本、收藏存在本地。
2. **每日职测一卷**：每天 7:30 由 `sd-zhi-ce` 生成的《山东事业编·职测》模拟卷 PDF（90 题 / 90 分钟），
   在网站「每日一卷」里按日期浏览 / 在线查看，小程序里可下载打开。
3. **AI 刷题**：每道题答完可点「AI 讲题」流式讲解并追问（OpenAI 兼容接口，默认 OpenCode Go
   `deepseek-v4.1-flash`）；另有「AI 出题」按模块现场生成 3–10 道单选题。
   AI 讲题按**花生十三体系**来：资料分析固定「【答案】→【速算】(方法名+关键一步)→【解算】→【易错点】」，
   其他模块先给答案和关键思路；后端按题目模块注入对应的「方法卡」（415 份数 / 假设分配 / 截位直除 / 盐水 /
   趋势倍数 / 代入排除 / 语境分析 / 加强削弱力度比较等）。
4. **方法库**：`methods/` 收录 20 篇花生十三体系方法论 markdown（资料分析、数量关系、言语理解、判断推理、
   常识判断、申论、策略与复盘），走 `GET /api/methods` / `GET /api/methods/:slug`，前端「方法」tab 阅读。

技术栈：**Rust（axum）后端 + uni-app（Vue 3 + Vite）前端**。H5 由 Rust 后端同源托管；
同一套前端可编译成**微信小程序**（`frontend/dist/build/mp-weixin`）。

- 旧版纯静态站（GitHub Pages）：https://ceg1225.github.io/gongkao-web/
- 仓库：https://github.com/CEG1225/gongkao-web

## 目录结构

```
index.html css/ js/      旧版纯静态站（GitHub Pages 用，仍在）
data/ images/            题库 JSON 分片与配图（旧版与 Rust 后端共用）
server/                  Rust 后端（axum）
  src/main.rs              路由：/api/meta /api/modules/:slug /api/q/:slug/:block /api/news
                                /api/papers /api/papers/:name /api/ai/ask /api/ai/ask_sync /api/ai/generate
                                静态：/data /images /（前端 H5 构建物）
  src/ai.rs                AI 讲题 / AI 出题（streaming + sync），上游 OpenCode Go
  gongkao-server.service   systemd 单元示例
frontend/                uni-app 前端（Vue 3 + Vite）
  src/pages/index          首页（统计、模块入口、最新公告）
  src/pages/practice/setup 刷题设置（模块 / 题型 / 年份 / 地区 / 题量 / 顺序）
  src/pages/practice/quiz  答题 + 解析 + AI 讲题（流式）
  src/pages/papers         每日一卷（PDF 列表 / 查看）
  src/pages/news           招考资讯 + 官方入口
  src/pages/ai             AI 出题
  src/pages/mine           我的（错题本 / 收藏 / 统计）
  src/api.js               接口封装（H5 流式 SSE，小程序自动回落 ask_sync）
  src/store.js             本地存储（答题记录 / 错题本 / 收藏 / 会话）
scripts/build_data.py    题库 → data/ + images/
scripts/fetch_news.py    抓公告 → data/announcements.json
```

## 本地运行 / 部署

```bash
# 1) Rust 后端（默认 0.0.0.0:8096）
cd server && cargo build --release && ./target/release/gongkao-server

# 2) 前端 H5 构建（产物 frontend/dist/build/h5，由后端同源托管）
cd frontend && npm install && npm run build:h5

# 浏览器打开 http://127.0.0.1:8096/
```

systemd（本机已启用）：

```bash
cp server/gongkao-server.service /etc/systemd/system/
systemctl daemon-reload && systemctl enable --now gongkao-server
```

后端环境变量（也可写在 `/root/.hermes/.env`，启动时自动读）：

| 变量 | 默认 | 说明 |
| --- | --- | --- |
| `BIND_ADDR` | `0.0.0.0:8096` | 监听地址 |
| `DATA_DIR` / `IMAGES_DIR` | 仓库 `data/` `images/` | 题库数据与配图 |
| `FRONTEND_DIST` | `frontend/dist/build/h5` | H5 构建物 |
| `PAPERS_DIR` | `/root/projects/sd-zhi-ce/output` | 每日职测 PDF 目录 |
| `AI_BASE_URL` | `https://opencode.ai/inference/go/openai/v1` | OpenAI 兼容接口 |
| `AI_API_KEY` | 回落 `OPENCODE_GO_API_KEY` | 密钥 |
| `AI_MODEL` | `deepseek-v4.1-flash` | 模型 |

> OpenCode Go 端点每个请求都要带 `x-opencode-session` 头（缺了返回 400 MissingSessionID），后端已自动加。
> AI 讲解默认走 SSE 流式（`/api/ai/ask`）；小程序不支持 fetch 流时改用 `/api/ai/ask_sync` 一次性返回。

## 微信小程序

```bash
cd frontend
# 构建时指定后端 HTTPS 地址（小程序要求 https 且域名已在小程序后台配置 request/downloadFile 合法域名）
VITE_API_BASE=https://你的域名 npm run build:mp-weixin
# 微信开发者工具导入 frontend/dist/build/mp-weixin
```

- `frontend/src/manifest.json` 已填 AppID `wxedd56d08069c3333`（小程序名「行测栈」，简称「测栈」）。
- 局域网调试（当前阶段）：后端在本机 `192.168.6.2:8096`，用
  `VITE_API_BASE=http://192.168.6.2:8096 npm run build:mp-weixin` 构建，产物 `frontend/dist/build/mp-weixin`
  的 `project.config.json` 已带 `appid` + `urlCheck: false`；微信开发者工具导入该目录，详情 → 本地设置勾选
  「不校验合法域名」，手机与这台机器连同一个局域网即可真机调试。
- 本地联调：不设 `VITE_API_BASE` 时默认请求 `http://127.0.0.1:8096`，开发者工具里勾「不校验合法域名」。
- 小程序端：公告 / 官方入口链接用 `uni.setClipboardData` 复制外链；PDF 用 `uni.downloadFile` + `uni.openDocument`。
- 上线还需：HTTPS 域名 + ICP 备案（微信要求）+ 域名加入 `request` / `downloadFile` 合法域名。

## 每日职测卷接入

后端 `/api/papers` 直接读 `sd-zhi-ce` 输出目录（`/root/projects/sd-zhi-ce/output`），按日期倒序列出
`山东事业编职测模拟卷_YYYY-MM-DD.pdf`，`/api/papers/<文件名>` 流式下载；前端「每日一卷」tab 展示。
cron（每天 7:30）生成新 PDF 后，网页 / 小程序刷新即可看到，无需额外步骤。

## 重新生成题库 / 资讯

```bash
# 题库（来源：GongkaoNaoku 的 kaogong.db；稀疏克隆只需分卷 + 90-图片）
python3 scripts/build_data.py --db /path/to/kaogong.db --img /path/to/90-图片
python3 scripts/fetch_news.py
```

## 数据来源与版权

- 题库（题干、选项、答案、解析、配图）来自开源项目 [GongkaoNaoku](https://github.com/jangviktor-web/GongkaoNaoku)，
  其原题与整理来自 [ERRRC/xingcezhenti](https://github.com/ERRRC/xingcezhenti)。
  **仅供个人学习备考，禁止商业使用与二次分发**（详见 `NOTICE.md`）。
- 招考公告由脚本抓取官方站点，只做标题级聚合并附原文链接，以官网原文为准。
- 本站自写代码（`index.html`、`css/`、`js/`、`scripts/`、`server/`、`frontend/src`）以 MIT 许可开源（见 `LICENSE`）。
- AI 生成的题目由模型产生，仅供练习，权威性不如真题，可能有误。
