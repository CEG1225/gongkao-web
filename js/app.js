/* 公考栈 — 行测题库 · 招考资讯
 * 纯静态前端：无框架、无构建。数据来自 data/ 下的 JSON 分片。
 *
 * 注意：本文件所有 innerHTML 只注入两类内容——(1) 本地构建产物 data/*.json 里的题干/解析 HTML
 * （来自本地题库，非用户输入）；(2) 所有外部文本（公告标题、题干摘要等）都先经 esc() 转义。
 */
'use strict';

const KEY = 'gongkao-web:v1';
const $ = (s, r = document) => r.querySelector(s);
const app = document.getElementById('app');

const state = {
  meta: null,
  idx: new Map(),      // slug -> 模块索引
  blocks: new Map(),   // "slug/block" -> 题目数组
  news: null,
  session: null,       // 当前练习
  lastRoute: null,
};

/* ---------------- 本地存储 ---------------- */
function loadStore() {
  let s = {};
  try { s = JSON.parse(localStorage.getItem(KEY) || '{}') || {}; } catch (e) { s = {}; }
  return {
    rec: s.rec || {},
    wrong: s.wrong || {},
    fav: s.fav || {},
    filter: Object.assign({
      mod: '', cat: '', year: '', region: '',
      count: '20', order: 'random', hideDoubt: true,
    }, s.filter || {}),
  };
}
const store = loadStore();
function saveStore() {
  try { localStorage.setItem(KEY, JSON.stringify(store)); } catch (e) { /* 隐私模式忽略 */ }
}

/* ---------------- 工具 ---------------- */
const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => (
  { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

/* 题库里有极少数配图在源库就缺失：加载失败时换成一个小标记，避免破图 */
document.addEventListener('error', (ev) => {
  const img = ev.target;
  if (!img || img.tagName !== 'IMG' || img.dataset.broken) return;
  img.dataset.broken = '1';
  const span = document.createElement('span');
  span.className = 'tag warn';
  span.textContent = '配图缺失：' + String(img.getAttribute('src') || '').split('/').pop();
  img.replaceWith(span);
}, true);
const nf = (n) => Number(n || 0).toLocaleString('en-US');
const pad2 = (n) => String(n).padStart(2, '0');
function fmtDate(ts) {
  const d = new Date(ts);
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}
function fmtDur(ms) {
  const s = Math.max(0, Math.round(ms / 1000));
  return `${pad2(Math.floor(s / 60))}:${pad2(s % 60)}`;
}
function mdLite(s) {
  if (!s) return '';
  const out = esc(s).replace(/\*\*(.+?)\*\*/g, '<b>$1</b>');
  return out.split(/\n/).map((line) => {
    if (!line.trim()) return '';
    if (/^\s*[-•]\s+/.test(line)) return '<p class="li">• ' + line.replace(/^\s*[-•]\s+/, '') + '</p>';
    if (/^\s*\d+[.、]\s*/.test(line)) return '<p class="li">' + line + '</p>';
    return '<p>' + line + '</p>';
  }).join('');
}
/* 解析类字段：有的带 HTML 有的纯文本 + markdown，自动判断 */
function rich(s) {
  if (!s) return '';
  return /<[a-z][\s\S]*>/i.test(s) ? s : mdLite(s);
}

/* ---------------- 数据加载 ---------------- */
async function jget(path) {
  const r = await fetch(path);
  if (!r.ok) throw new Error(`${path} → HTTP ${r.status}`);
  return r.json();
}
async function loadMeta() {
  if (!state.meta) state.meta = await jget('data/meta.json');
  return state.meta;
}
async function getIdx(slug) {
  if (state.idx.has(slug)) return state.idx.get(slug);
  const d = await jget(`data/modules/${slug}.json`);
  state.idx.set(slug, d);
  return d;
}
async function getBlock(slug, b) {
  const k = slug + '/' + b;
  if (state.blocks.has(k)) return state.blocks.get(k);
  const d = await jget(`data/q/${slug}/${b}.json`);
  state.blocks.set(k, d);
  return d;
}
async function loadNews() {
  if (!state.news) state.news = await jget('data/announcements.json');
  return state.news;
}

/* ---------------- 路由 ---------------- */
function route() {
  return (location.hash || '#/').replace(/^#\/?/, '').split('?')[0];
}
function hashParams() {
  const h = location.hash || '';
  const i = h.indexOf('?');
  if (i < 0) return {};
  return Object.fromEntries(new URLSearchParams(h.slice(i + 1)));
}
function markNav(r) {
  document.querySelectorAll('.nav a').forEach((a) => {
    a.classList.toggle('active', (a.dataset.r || '') === r);
  });
}
function setBadge(r, n) {
  const a = document.querySelector(`.nav a[data-r="${r}"]`);
  if (!a) return;
  let b = a.querySelector('.badge-n');
  if (n > 0) {
    if (!b) { b = document.createElement('span'); b.className = 'badge-n'; a.appendChild(b); }
    b.textContent = n;
  } else if (b) { b.remove(); }
}
function markBadges() {
  setBadge('wrong', Object.keys(store.wrong).length);
  setBadge('fav', Object.keys(store.fav).length);
}

async function render() {
  const r = route();
  markNav(r);
  try {
    if (r === '') await renderHome();
    else if (r === 'practice') await renderPractice();
    else if (r === 'news') await renderNews();
    else if (r === 'wrong') await renderWrong();
    else if (r === 'fav') await renderFav();
    else if (r === 'about') await renderAbout();
    else await renderHome();
  } catch (e) {
    app.innerHTML = `<div class="wrap"><div class="empty"><b>加载失败</b>
      <p>${esc(e && e.message)}</p>
      <p><button class="btn sm" onclick="location.reload()">重新加载</button></p></div></div>`;
  }
  markBadges();
  if (state.lastRoute !== r) window.scrollTo({ top: 0 });
  state.lastRoute = r;
}

/* ---------------- 首页 ---------------- */
function newsRow(it) {
  return `<div class="row">
    <div class="date">${esc(it.date || '——')}</div>
    <div class="main">
      <div class="title"><a href="${esc(it.url)}" target="_blank" rel="noopener">${esc(it.title)} ↗</a></div>
      <div class="meta">${esc(it.source)}</div>
    </div>
  </div>`;
}

async function renderHome() {
  const m = await loadMeta();
  let news = null;
  try { news = await loadNews(); } catch (e) { news = null; }
  let newsHtml = '<div class="empty">公告数据暂未生成：运行 <code>python3 scripts/fetch_news.py</code></div>';
  if (news && news.items && news.items.length) {
    newsHtml = `<div class="list">${news.items.slice(0, 4).map(newsRow).join('')}</div>`;
  }
  app.innerHTML = `<div class="wrap">
    <section class="hero">
      <span class="hero-eyebrow">公务员 · 事业单位 · 行测</span>
      <h1>把真题练成手感</h1>
      <p class="lead">${nf(m.total)} 道行测真题、${m.papers} 套历年试卷，六大模块全部带解析、最快解法与易错坑。
        另一个板块持续汇总潍坊 / 山东的招考公告与简章。</p>
      <div class="actions">
        <a class="btn primary" href="#/practice">开始刷题 →</a>
        <a class="btn" href="#/news">招考资讯</a>
        <button class="btn ghost" id="btn-lucky">随机来一题</button>
      </div>
    </section>

    <div class="stats">
      <div class="stat"><b>${nf(m.total)}</b><span>道行测真题</span></div>
      <div class="stat"><b>${m.papers}</b><span>套历年试卷</span></div>
      <div class="stat"><b>${m.modules.length}</b><span>大模块</span></div>
      <div class="stat"><b>${esc(m.years[0])}–${esc(m.years[m.years.length - 1])}</b><span>年份覆盖</span></div>
    </div>

    <div class="section-head"><h2>按模块练习</h2><span class="sub">进入后可再按题型 / 年份 / 地区筛题</span></div>
    <div class="mod-grid">
      ${m.modules.map((x) => `<a class="mod-card" href="#/practice?m=${esc(x.slug)}">
        <h3>${esc(x.name)}</h3>
        <div class="count">${nf(x.count)} 题 · ${x.categories.length} 类题型</div>
        <p>${x.categories.slice(0, 3).map((c) => esc(c.name) + ' ' + nf(c.count)).join(' · ')}</p>
      </a>`).join('')}
    </div>

    <div class="section-head"><h2>最新招考资讯</h2><span class="sub">${news ? '更新于 ' + esc(news.fetched_at) : ''}</span>
      <a class="more" href="#/news">全部 →</a></div>
    ${newsHtml}

    <div class="note"><b>数据说明：</b>题库来自开源整理（GongkaoNaoku / ERRRC xingcezhenti），
      仅限个人学习；公告由官方站点定时抓取，以官网为准。</div>
  </div>`;
}

/* ---------------- 练习：设置 ---------------- */
function renderPracticeSetup() {
  const m = state.meta;
  const f = store.filter;
  const modOpts = [`<option value="">全部模块（${nf(m.total)} 题）</option>`]
    .concat(m.modules.map((x) => `<option value="${esc(x.slug)}" ${f.mod === x.slug ? 'selected' : ''}>${esc(x.name)}（${nf(x.count)}）</option>`)).join('');
  const years = m.years.slice().reverse();
  const yearOpts = [
    '<option value="">不限年份</option>',
    `<option value="r3" ${f.year === 'r3' ? 'selected' : ''}>近 3 年</option>`,
    `<option value="r5" ${f.year === 'r5' ? 'selected' : ''}>近 5 年</option>`,
  ].concat(years.map((y) => `<option value="${esc(y)}" ${f.year === y ? 'selected' : ''}>${esc(y)} 年</option>`)).join('');
  const regionOpts = ['<option value="">不限地区</option>']
    .concat(m.regions.map((r) => `<option value="${esc(r)}" ${f.region === r ? 'selected' : ''}>${esc(r)}</option>`)).join('');

  app.innerHTML = `<div class="wrap">
    <div class="section-head"><h2>刷题</h2><span class="sub">按条件抽一组题，答题后立刻看解析</span></div>
    <form class="panel" id="form-start">
      <div class="form-grid">
        <div class="field"><label for="f-mod">模块</label>
          <select id="f-mod">${modOpts}</select></div>
        <div class="field"><label for="f-cat">题型</label>
          <select id="f-cat"><option value="">全部题型</option></select></div>
        <div class="field"><label for="f-year">年份</label>
          <select id="f-year">${yearOpts}</select></div>
        <div class="field"><label for="f-region">地区</label>
          <select id="f-region">${regionOpts}</select></div>
        <div class="field"><label for="f-count">题量</label>
          <select id="f-count">
            ${['10', '20', '30', '50'].map((n) => `<option value="${n}" ${f.count === n ? 'selected' : ''}>${n} 题</option>`).join('')}
          </select></div>
        <div class="field"><label for="f-order">顺序</label>
          <select id="f-order">
            <option value="random" ${f.order === 'random' ? 'selected' : ''}>随机抽题</option>
            <option value="new" ${f.order === 'new' ? 'selected' : ''}>年份新 → 旧</option>
            <option value="old" ${f.order === 'old' ? 'selected' : ''}>年份旧 → 新</option>
          </select></div>
      </div>
      <label class="check"><input type="checkbox" id="f-doubt" ${f.hideDoubt ? 'checked' : ''}>排除标注「疑点」的题（答案/解析存疑）</label>
      <div class="form-foot">
        <button class="btn primary" id="btn-start" type="submit">开始练习</button>
        <span class="hint" id="start-hint">答题进度、错题本与收藏都存在本机浏览器里</span>
      </div>
    </form>
    <div class="note">快捷键：<b>A/B/C/D</b> 选答案，<b>Enter</b> 提交 / 下一题。中途退出可随时回来，
      错题和收藏会保留。</div>
  </div>`;

  const catSel = $('#f-cat');
  function fillCats() {
    const slug = $('#f-mod').value;
    let cats = [];
    if (slug) {
      const mod = m.modules.find((x) => x.slug === slug);
      cats = mod ? mod.categories : [];
    }
    catSel.innerHTML = '<option value="">全部题型</option>' +
      cats.map((c) => `<option value="${esc(c.name)}" ${f.cat === c.name ? 'selected' : ''}>${esc(c.name)}（${nf(c.count)}）</option>`).join('');
    catSel.disabled = !slug;
    if (!slug) f.cat = '';
  }
  $('#f-mod').addEventListener('change', () => { f.mod = $('#f-mod').value; f.cat = ''; fillCats(); });
  fillCats();

  $('#form-start').addEventListener('submit', async (ev) => {
    ev.preventDefault();
    f.mod = $('#f-mod').value;
    f.cat = $('#f-cat').value;
    f.year = $('#f-year').value;
    f.region = $('#f-region').value;
    f.count = $('#f-count').value;
    f.order = $('#f-order').value;
    f.hideDoubt = $('#f-doubt').checked;
    saveStore();
    const btn = $('#btn-start');
    btn.disabled = true;
    btn.textContent = '抽题中…';
    try {
      const n = await startFromFilter();
      if (!n) {
        $('#start-hint').textContent = '这个条件下没有题目，换个筛选试试。';
        btn.disabled = false; btn.textContent = '开始练习';
      }
    } catch (e) {
      $('#start-hint').textContent = '加载失败：' + e.message;
      btn.disabled = false; btn.textContent = '开始练习';
    }
  });
}

async function startFromFilter() {
  const m = state.meta;
  const f = store.filter;
  const slugs = f.mod ? [f.mod] : m.modules.map((x) => x.slug);
  const idxs = await Promise.all(slugs.map(getIdx));

  const maxYear = Math.max.apply(null, m.years.map(Number));
  let ymin = null, ymax = null;
  if (f.year === 'r3') ymin = maxYear - 2;
  else if (f.year === 'r5') ymin = maxYear - 4;

  const pool = [];
  for (const d of idxs) {
    for (const it of d.items) {
      if (f.cat && it.c !== f.cat) continue;
      if (ymin != null && Number(it.y || 0) < ymin) continue;
      if (ymax != null && Number(it.y || 0) > ymax) continue;
      if (f.year && f.year !== 'r3' && f.year !== 'r5' && it.y !== f.year) continue;
      if (f.region && it.r !== f.region) continue;
      if (f.hideDoubt && it.d) continue;
      pool.push({ s: d.slug, m: d.module, b: it.b, i: it.i, q: it.q, y: it.y, c: it.c, t: it.t });
    }
  }
  if (!pool.length) return 0;

  if (f.order === 'shuffle' || f.order === 'random') {
    for (let i = pool.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [pool[i], pool[j]] = [pool[j], pool[i]];
    }
  } else if (f.order === 'new') {
    pool.sort((a, b) => Number(b.y || 0) - Number(a.y || 0));
  } else {
    pool.sort((a, b) => Number(a.y || 0) - Number(b.y || 0));
  }
  const n = Math.min(Number(f.count) || 20, pool.length);
  state.session = {
    refs: pool.slice(0, n), idx: 0, ans: {}, q: null, picked: null, startedAt: Date.now(),
  };
  state.lastRoute = null;
  await renderQuiz();
  return n;
}

async function startLucky() {
  const m = await loadMeta();
  const slug = m.modules[Math.floor(Math.random() * m.modules.length)].slug;
  const d = await getIdx(slug);
  const it = d.items[Math.floor(Math.random() * d.items.length)];
  state.session = {
    refs: [{ s: d.slug, m: d.module, b: it.b, i: it.i, q: it.q, y: it.y, c: it.c, t: it.t }],
    idx: 0, ans: {}, q: null, picked: null, startedAt: Date.now(),
  };
  state.lastRoute = null;
  await renderQuiz();
}

/* ---------------- 练习：答题 ---------------- */
async function renderPractice() {
  const p = hashParams();
  if (p.m) {
    state.session = null;
    store.filter.mod = p.m;
    store.filter.cat = '';
    saveStore();
  }
  if (!state.session) { renderPracticeSetup(); return; }
  await renderQuiz();
}

async function renderQuiz() {
  const s = state.session;
  if (!s) { renderPracticeSetup(); return; }
  if (s.idx >= s.refs.length) { renderFinish(); return; }
  const ref = s.refs[s.idx];

  if (!s.q || s.q.q !== ref.q) {
    app.innerHTML = '<div class="wrap"><div class="empty">正在加载题目…</div></div>';
    const blk = await getBlock(ref.s, ref.b);
    let q = blk[ref.i];
    if (!q || q.q !== ref.q) q = blk.find((x) => x.q === ref.q);
    s.q = q || null;
    s.picked = null;
    if (!s.q) {
      app.innerHTML = `<div class="wrap"><div class="empty"><b>题目数据缺失</b><p>${esc(ref.q)}</p></div></div>`;
      return;
    }
  }
  paintQuiz();
}

function expBlock(title, body, cls) {
  if (!body) return '';
  return `<div class="exp-block ${cls || ''}"><h4>${title}</h4><div class="body">${body}</div></div>`;
}

function paintQuiz() {
  const s = state.session;
  const q = s.q;
  const ref = s.refs[s.idx];
  const answered = s.ans[s.idx];
  const picked = answered ? answered.pick : s.picked;

  const pct = s.refs.length ? Math.round((s.idx / s.refs.length) * 100) : 0;
  const okCount = Object.values(s.ans).filter((x) => x.ok).length;
  const badCount = Object.values(s.ans).filter((x) => !x.ok).length;

  const showMat = q.material && (q.module === '资料分析' || q.material_ref);
  const matHtml = showMat ? `<details class="material" ${q.module === '资料分析' ? 'open' : ''}>
      <summary>${q.module === '资料分析' ? '材料（本组题共用）' : '同组材料 ' + esc(q.material_ref)}</summary>
      <div class="material-body">${q.material}</div>
    </details>` : '';

  const opts = (q.options || []).map((o) => {
    const txt = (o.html || '').trim();
    const showTxt = txt && txt !== o.key;
    let cls = 'opt';
    if (answered) {
      if (o.key === q.answer) cls += ' correct';
      else if (o.key === picked) cls += ' wrong';
    } else if (picked === o.key) cls += ' selected';
    return `<li><button type="button" class="${cls}" data-key="${esc(o.key)}" ${answered ? 'disabled' : ''}>
      <span class="opt-key">${esc(o.key)}</span>
      ${showTxt ? `<span class="opt-text">${txt}</span>` : ''}
    </button></li>`;
  }).join('');

  const tags = [q.module, q.category, q.year ? q.year + ' 年' : '', q.region,
    q.freq ? '出现 ' + q.freq + ' 次' : ''].filter(Boolean)
    .map((t) => `<span class="tag">${esc(t)}</span>`).join('');
  const doubtTag = q.doubt ? '<span class="tag warn">原库标注：疑点</span>' : '';

  let verdict = '';
  if (answered) {
    verdict = answered.ok
      ? `<div class="verdict ok">✓ 回答正确 —— 答案 <b>${esc(q.answer)}</b></div>`
      : `<div class="verdict bad">✕ 回答错误 —— 你选 <b>${esc(answered.pick)}</b>，正确答案是 <b>${esc(q.answer)}</b></div>`;
  }

  let explain = '';
  if (answered) {
    const isFav = !!store.fav[q.q];
    explain = `<div class="explain">
      ${expBlock('答案', `<span>${esc(q.answer)}</span>`, 'answer')}
      ${expBlock('解析', rich(q.analysis))}
      ${expBlock('⚡ 最快解法', mdLite(q.fastest), 'fast')}
      ${expBlock('⚠ 易错坑', mdLite(q.pitfalls), 'warn')}
      ${expBlock('🧩 母题 / 口诀', mdLite(q.mother))}
      ${expBlock('🧭 审题路径', mdLite(q.reasoning))}
      ${expBlock('设问模型', mdLite(q.ask_model))}
      ${expBlock('考点', esc(q.kadian))}
    </div>
    <div class="qactions">
      <button class="btn primary" id="btn-next">${s.idx + 1 >= s.refs.length ? '完成练习' : '下一题 →'}</button>
      <button class="btn sm ghost" data-act="fav">${isFav ? '★ 已收藏' : '☆ 收藏本题'}</button>
      <span style="flex:1"></span>
      <span class="meta" style="color:var(--muted);font-size:12.5px">Enter 继续</span>
    </div>`;
  } else {
    explain = `<div class="qactions">
      <button class="btn primary" id="btn-submit" ${picked ? '' : 'disabled'}>提交答案</button>
      <button class="btn ghost" data-act="skip">跳过</button>
      <span class="meta" style="color:var(--muted);font-size:12.5px">A/B/C/D 选择 · Enter 提交</span>
    </div>`;
  }

  app.innerHTML = `<div class="wrap">
    <div class="quiz-head">
      <span class="pill">第 <b>${s.idx + 1}</b> / ${s.refs.length} 题</span>
      <span class="pill">✅ <b>${okCount}</b></span>
      <span class="pill">❌ <b>${badCount}</b></span>
      <span class="spacer"></span>
      <button class="btn sm ghost" data-act="exit">结束练习</button>
    </div>
    <div class="progress"><i style="width:${pct}%"></i></div>
    <div class="qcard">
      <div class="qmeta">${tags}${doubtTag}${q.paper ? '<span style="margin-left:auto">' + esc(q.paper) + '</span>' : ''}</div>
      ${matHtml}
      <div class="stem">${q.stem || ''}</div>
      <ul class="options">${opts}</ul>
      ${verdict}
      ${explain}
    </div>
    <div class="note">题库：GongkaoNaoku / ERRRC xingcezhenti（仅限个人学习）。题号 ${esc(q.q)}。</div>
  </div>`;
  s.picked = answered ? answered.pick : s.picked;
}

function submitAnswer() {
  const s = state.session;
  if (!s || !s.q || !s.picked || s.ans[s.idx]) return;
  const q = s.q;
  const ok = s.picked === q.answer;
  s.ans[s.idx] = { pick: s.picked, ok };
  store.rec[q.q] = { ok: ok ? 1 : 0, ts: Date.now() };
  const ref = s.refs[s.idx];
  const mini = {
    ts: Date.now(), t: (ref.t || '').slice(0, 90), m: q.module, c: q.category,
    s: ref.s, b: ref.b, i: ref.i, y: q.year || '', q: q.q,
  };
  if (ok) {
    if (store.wrong[q.q]) delete store.wrong[q.q];
  } else {
    store.wrong[q.q] = mini;
  }
  saveStore();
  paintQuiz();
}

function nextQuestion() {
  const s = state.session;
  if (!s) return;
  s.idx += 1;
  s.q = null;
  s.picked = null;
  if (s.idx >= s.refs.length) { renderFinish(); return; }
  renderQuiz();
}

function renderFinish() {
  const s = state.session;
  const total = s.refs.length;
  const answered = Object.values(s.ans);
  const ok = answered.filter((x) => x.ok).length;
  const score = total ? Math.round((ok / total) * 100) : 0;
  const used = fmtDur(Date.now() - s.startedAt);
  const wrongRows = Object.entries(s.ans).filter(([, v]) => !v.ok).map(([i]) => {
    const ref = s.refs[Number(i)];
    return `<div class="row">
      <div class="main"><div class="preview">${esc(ref.t || '')}</div>
        <div class="meta">${esc(ref.m)} · ${esc(ref.c || '')}${ref.y ? ' · ' + esc(ref.y) + ' 年' : ''}</div></div>
    </div>`;
  }).join('');

  app.innerHTML = `<div class="wrap">
    <div class="panel finish">
      <div class="score">${score}<small> 分</small></div>
      <div class="meta">共 ${total} 题 · 答对 ${ok} · 答错 ${total - ok} · 用时 ${used}</div>
      <div class="actions" style="display:flex;gap:10px;justify-content:center;flex-wrap:wrap">
        <button class="btn primary" id="btn-again">再来一组</button>
        <a class="btn" href="#/wrong">错题本</a>
        <a class="btn ghost" href="#/">回首页</a>
      </div>
    </div>
    ${wrongRows ? `<div class="section-head"><h2>本组错题</h2><span class="sub">已自动收进错题本</span></div><div class="list">${wrongRows}</div>` : ''}
  </div>`;
  if (s.finished) return;
  s.finished = true;
}

/* ---------------- 错题本 / 收藏 ---------------- */
function miniRow(qid, mini, kind) {
  return `<div class="row">
    <div class="main">
      <div class="preview">${esc(mini.t || '')}</div>
      <div class="meta">${esc(mini.m || '')}${mini.c ? ' · ' + esc(mini.c) : ''}${mini.y ? ' · ' + esc(mini.y) + ' 年' : ''} · 记录于 ${fmtDate(mini.ts)}</div>
    </div>
    <div class="side">
      <button class="btn sm" data-act="${kind}-redo" data-qid="${esc(qid)}">复练</button>
      <button class="btn sm danger" data-act="${kind}-rm" data-qid="${esc(qid)}">移除</button>
    </div>
  </div>`;
}

function renderWrong() {
  const entries = Object.entries(store.wrong).sort((a, b) => b[1].ts - a[1].ts);
  if (!entries.length) {
    app.innerHTML = `<div class="wrap">
      <div class="section-head"><h2>错题本</h2></div>
      <div class="empty"><b>还没有错题</b><p>刷题时答错的题会自动出现在这里。</p>
        <p><a class="btn primary" href="#/practice">去刷题</a></p></div></div>`;
    return;
  }
  app.innerHTML = `<div class="wrap">
    <div class="section-head"><h2>错题本</h2><span class="sub">共 ${entries.length} 题 · 答对后自动移出</span>
      <button class="btn sm ghost more" data-act="wrong-clear">全部清空</button></div>
    <div class="list">${entries.map(([qid, mini]) => miniRow(qid, mini, 'wrong')).join('')}</div>
  </div>`;
}

function renderFav() {
  const entries = Object.entries(store.fav).sort((a, b) => b[1].ts - a[1].ts);
  if (!entries.length) {
    app.innerHTML = `<div class="wrap">
      <div class="section-head"><h2>收藏</h2></div>
      <div class="empty"><b>还没有收藏</b><p>答题查看解析时，可以点「☆ 收藏本题」。</p>
        <p><a class="btn primary" href="#/practice">去刷题</a></p></div></div>`;
    return;
  }
  app.innerHTML = `<div class="wrap">
    <div class="section-head"><h2>收藏</h2><span class="sub">共 ${entries.length} 题</span>
      <button class="btn sm ghost more" data-act="fav-clear">全部清空</button></div>
    <div class="list">${entries.map(([qid, mini]) => miniRow(qid, mini, 'fav')).join('')}</div>
  </div>`;
}

function startFromMinis(mapped) {
  // mapped: [{s,b,i,q,m,c,y,t}]
  const refs = [];
  for (const e of mapped) {
    const [qid, mini] = e;
    if (!mini || !mini.s) continue;
    refs.push({ s: mini.s, b: mini.b, i: mini.i, q: qid, m: mini.m || '', c: mini.c || '',
      y: mini.y || '', t: mini.t || '' });
  }
  if (!refs.length) return false;
  state.session = { refs, idx: 0, ans: {}, q: null, picked: null, startedAt: Date.now() };
  state.lastRoute = null;
  location.hash = '#/practice';
  if (route() === 'practice') renderQuiz();
  return true;
}

/* ---------------- 资讯 ---------------- */
async function renderNews() {
  const n = await loadNews();
  const items = n.items || [];
  const portals = n.portals || [];
  app.innerHTML = `<div class="wrap">
    <div class="section-head"><h2>招考资讯</h2>
      <span class="sub">抓取于 ${esc(n.fetched_at || '未知')} · 共 ${items.length} 条</span></div>
    ${items.length
      ? `<div class="list">${items.map(newsRow).join('')}</div>`
      : '<div class="empty"><b>暂无公告</b><p>运行 <code>python3 scripts/fetch_news.py</code> 重新抓取。</p></div>'}
    <div class="section-head"><h2>官方入口</h2><span class="sub">以官网原文为准</span></div>
    <div class="portals">${portals.map((p) => `<a class="portal" href="${esc(p.url)}" target="_blank" rel="noopener">${esc(p.name)} <span>${esc(p.url.replace(/^https?:\/\//, ''))}</span></a>`).join('')}</div>
    <div class="note"><b>抓取范围：</b>潍坊市人社局（通知公告 / 考试鉴定）、灯塔·潍坊党建在线（录用公务员）、
      潍坊市卫健委、潍坊市教育局、山东省人社厅通知公告。只保留「招聘 / 招录 / 考试录用 / 选调 / 遴选 / 人才引进」类
      公告、简章与职位表；县市区公告在各自政府网发布，未逐县抓取。
      ${n.warnings && n.warnings.length ? '<br>本次抓取有 ' + n.warnings.length + ' 个源失败：' + esc(n.warnings.join('；')) : ''}
    </div>
  </div>`;
}

/* ---------------- 关于 ---------------- */
async function renderAbout() {
  const m = await loadMeta();
  app.innerHTML = `<div class="wrap">
    <div class="section-head"><h2>关于</h2><span class="sub">一个纯静态的公考题库 + 招考资讯站</span></div>
    <div class="panel">
      <p>本站把 ${nf(m.total)} 道行测真题（${m.papers} 套试卷，${esc(m.years[0])}–${esc(m.years[m.years.length - 1])}）整理成可筛选、可练习的页面，
      并提供潍坊 / 山东的招考公告聚合。答题记录、错题本、收藏只保存在你自己的浏览器里（localStorage），不上传任何数据。</p>
      <h3>数据来源与版权</h3>
      <p>题库来自开源项目 <a href="https://github.com/jangviktor-web/GongkaoNaoku" target="_blank" rel="noopener">GongkaoNaoku</a>，
      其原题与整理来自 <a href="https://github.com/ERRRC/xingcezhenti" target="_blank" rel="noopener">ERRRC/xingcezhenti</a>。
      题目与配图版权归原作者与原题库平台所有，<b>仅供个人学习备考，请勿商用或二次分发</b>。本站代码以 MIT 许可开源。</p>
      <h3>公告</h3>
      <p>公告由脚本定时抓取自官方站点，只做标题级聚合并附原文链接；报名条件、时间节点请以官网原文为准。</p>
      <h3>统计</h3>
      <p>${m.modules.map((x) => esc(x.name) + ' ' + nf(x.count) + ' 题').join(' · ')}</p>
      <p style="color:var(--muted);font-size:13px">数据生成于 ${esc(m.generated)}</p>
    </div>
  </div>`;
}

/* ---------------- 事件委托 ---------------- */
app.addEventListener('click', async (ev) => {
  const opt = ev.target.closest('.opt');
  if (opt) {
    const s = state.session;
    if (!s || s.ans[s.idx]) return;
    const key = opt.dataset.key;
    if (s.picked !== key) { s.picked = key; paintQuiz(); }
    return;
  }
  const el = ev.target.closest('[data-act], #btn-submit, #btn-next, #btn-again, #btn-lucky');
  if (!el) return;
  const id = el.id;
  const act = el.dataset.act;

  if (id === 'btn-lucky') { await startLucky(); return; }
  if (id === 'btn-submit') { submitAnswer(); return; }
  if (id === 'btn-next') { nextQuestion(); return; }
  if (id === 'btn-again') { state.session = null; renderPracticeSetup(); return; }

  if (act === 'exit') {
    if (Object.keys(state.session ? state.session.ans : {}).length && !confirm('结束这组练习？已答部分会保留记录。')) return;
    state.session = null;
    renderPracticeSetup();
    return;
  }
  if (act === 'skip') {
    const s = state.session;
    if (!s || s.ans[s.idx]) return;
    nextQuestion();
    return;
  }
  if (act === 'fav') {
    const s = state.session;
    if (!s || !s.q) return;
    const q = s.q, ref = s.refs[s.idx];
    if (store.fav[q.q]) delete store.fav[q.q];
    else store.fav[q.q] = { ts: Date.now(), t: (ref.t || '').slice(0, 90), m: q.module,
      c: q.category, s: ref.s, b: ref.b, i: ref.i, y: q.year || '', q: q.q };
    saveStore();
    paintQuiz();
    markBadges();
    return;
  }
  if (act === 'wrong-redo' || act === 'fav-redo') {
    const qid = el.dataset.qid;
    const src = act === 'wrong-redo' ? store.wrong : store.fav;
    if (src[qid]) startFromMinis([[qid, src[qid]]]);
    return;
  }
  if (act === 'wrong-rm' || act === 'fav-rm') {
    const qid = el.dataset.qid;
    const src = act === 'wrong-rm' ? store.wrong : store.fav;
    delete src[qid];
    saveStore();
    markBadges();
    if (act === 'wrong-rm') renderWrong(); else renderFav();
    return;
  }
  if (act === 'wrong-clear' || act === 'fav-clear') {
    const src = act === 'wrong-clear' ? store.wrong : store.fav;
    if (!Object.keys(src).length) return;
    if (!confirm('确定全部清空？此操作不可恢复。')) return;
    for (const k of Object.keys(src)) delete src[k];
    saveStore();
    markBadges();
    if (act === 'wrong-clear') renderWrong(); else renderFav();
    return;
  }
});

/* ---------------- 键盘 ---------------- */
document.addEventListener('keydown', (ev) => {
  if (route() !== 'practice' || !state.session || !state.session.q) return;
  const s = state.session;
  const tag = (ev.target && ev.target.tagName || '').toLowerCase();
  if (tag === 'input' || tag === 'select' || tag === 'textarea') return;
  const k = ev.key.toUpperCase();
  if (!s.ans[s.idx]) {
    if (['A', 'B', 'C', 'D'].includes(k)) {
      ev.preventDefault();
      if (s.picked !== k) { s.picked = k; paintQuiz(); }
    } else if (ev.key === 'Enter' && s.picked) {
      if (tag === 'button') return; // 让按钮自己响应
      ev.preventDefault();
      submitAnswer();
    }
  } else if (ev.key === 'Enter') {
    if (tag === 'button') return;
    ev.preventDefault();
    nextQuestion();
  }
});

/* ---------------- 启动 ---------------- */
async function init() {
  try {
    await loadMeta();
  } catch (e) {
    app.innerHTML = `<div class="wrap"><div class="empty"><b>数据未找到</b>
      <p>${esc(e.message)}</p><p>请先运行 <code>python3 scripts/build_data.py</code> 生成 data/。</p></div></div>`;
    return;
  }
  window.addEventListener('hashchange', render);
  if (!location.hash) history.replaceState(null, '', '#/');
  markNav(route());
  await render();
}
init();
