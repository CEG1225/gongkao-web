// 本地存储：答题记录 / 错题本 / 收藏 / 筛选条件 / 当前练习会话
// 数据只存在设备本地（uni storage），不上传。

const KEY = 'gongkao_v1'
const SESSION_KEY = 'gongkao_session'
const PREFILTER_KEY = 'gongkao_prefilter'

function load() {
  let s = {}
  try { s = uni.getStorageSync(KEY) || {} } catch (e) { s = {} }
  if (typeof s === 'string') {
    try { s = JSON.parse(s) } catch (e) { s = {} }
  }
  return {
    rec: s.rec || {},
    wrong: s.wrong || {},
    fav: s.fav || {},
    filter: Object.assign({
      mod: '', cat: '', year: '', region: '', count: '20', order: 'random', hideDoubt: true,
    }, s.filter || {}),
  }
}

function save(data) {
  try { uni.setStorageSync(KEY, data) } catch (e) { /* 存储满/隐私模式忽略 */ }
}

export function getStore() {
  return load()
}

export function getFilter() {
  return load().filter
}

export function setFilter(f) {
  const d = load()
  d.filter = Object.assign(d.filter, f)
  save(d)
}

export function isFav(qid) {
  return !!load().fav[qid]
}

export function isWrong(qid) {
  return !!load().wrong[qid]
}

function miniOf(q, ref) {
  const t = String(ref && ref.t || '').slice(0, 90)
  return {
    ts: Date.now(), t,
    m: q.module || '', c: q.category || '', s: (ref && ref.s) || '', b: (ref && ref.b) || 0,
    i: (ref && ref.i) || 0, y: q.year || '', q: q.q || (ref && ref.q) || '',
  }
}

/** 记一条答题：答对 → 若在错题本则移出；答错 → 进错题本 */
export function recordAnswer(q, ref, ok) {
  const d = load()
  d.rec[q.q] = { ok: ok ? 1 : 0, ts: Date.now() }
  if (ok) delete d.wrong[q.q]
  else d.wrong[q.q] = miniOf(q, ref)
  save(d)
}

export function toggleFav(q, ref) {
  const d = load()
  if (d.fav[q.q]) delete d.fav[q.q]
  else d.fav[q.q] = miniOf(q, ref)
  save(d)
  return !!d.fav[q.q]
}

export function removeWrong(qid) {
  const d = load()
  delete d.wrong[qid]
  save(d)
}

export function clearWrong() {
  const d = load()
  d.wrong = {}
  save(d)
}

export function clearFav() {
  const d = load()
  d.fav = {}
  save(d)
}

export function stats() {
  const d = load()
  const rec = Object.values(d.rec)
  const answered = rec.length
  const correct = rec.filter((x) => x.ok).length
  return {
    answered,
    correct,
    total: answered,
    rate: answered ? Math.round((correct / answered) * 100) : 0,
    wrongCount: Object.keys(d.wrong).length,
    favCount: Object.keys(d.fav).length,
  }
}

export function wrongList() {
  const d = load()
  return Object.entries(d.wrong).map(([qid, m]) => Object.assign({ qid }, m))
    .sort((a, b) => b.ts - a.ts)
}

export function favList() {
  const d = load()
  return Object.entries(d.fav).map(([qid, m]) => Object.assign({ qid }, m))
    .sort((a, b) => b.ts - a.ts)
}

// ---------- 当前练习会话 ----------
export function saveSession(s) {
  try { uni.setStorageSync(SESSION_KEY, s) } catch (e) { /* ignore */ }
}

export function loadSession() {
  try {
    const s = uni.getStorageSync(SESSION_KEY)
    return s && s.refs && s.refs.length ? s : null
  } catch (e) {
    return null
  }
}

export function clearSession() {
  try { uni.removeStorageSync(SESSION_KEY) } catch (e) { /* ignore */ }
}

export function setPrefilter(mod) {
  try { uni.setStorageSync(PREFILTER_KEY, mod) } catch (e) { /* ignore */ }
}

export function takePrefilter() {
  try {
    const v = uni.getStorageSync(PREFILTER_KEY)
    if (v) {
      uni.removeStorageSync(PREFILTER_KEY)
      return v
    }
  } catch (e) { /* ignore */ }
  return ''
}
