// 后端接口封装（Rust 后端，默认 8096 端口）
// H5 由后端同源托管时 BASE 为空；小程序需在构建时设置 VITE_API_BASE（H5 域名/HTTPS）

let BASE = import.meta.env.VITE_API_BASE || ''
// #ifndef H5
if (!BASE) BASE = 'http://127.0.0.1:8096' // 小程序本地调试：需在开发者工具勾选“不校验合法域名”
// #endif

export function apiBase() {
  return BASE
}

const cache = new Map()

function getJSON(path) {
  return new Promise((resolve, reject) => {
    uni.request({
      url: BASE + path,
      method: 'GET',
      timeout: 30000,
      success: (res) => {
        if (res.statusCode >= 200 && res.statusCode < 300) resolve(res.data)
        else reject(new Error('HTTP ' + res.statusCode))
      },
      fail: (e) => reject(new Error((e && e.errMsg) || '网络错误')),
    })
  })
}

function postJSON(path, data, timeout = 60000) {
  return new Promise((resolve, reject) => {
    uni.request({
      url: BASE + path,
      method: 'POST',
      data,
      header: { 'Content-Type': 'application/json' },
      timeout,
      success: (res) => {
        if (res.statusCode >= 200 && res.statusCode < 300) resolve(res.data)
        else {
          const msg = (res.data && res.data.error) || ('HTTP ' + res.statusCode)
          reject(new Error(msg))
        }
      },
      fail: (e) => reject(new Error((e && e.errMsg) || '网络错误')),
    })
  })
}

export const api = {
  meta() {
    return getJSON('/api/meta')
  },
  async moduleIndex(slug) {
    if (cache.has('mod:' + slug)) return cache.get('mod:' + slug)
    const d = await getJSON('/api/modules/' + slug)
    cache.set('mod:' + slug, d)
    return d
  },
  async block(slug, b) {
    const k = 'blk:' + slug + '/' + b
    if (cache.has(k)) return cache.get(k)
    const d = await getJSON(`/api/q/${slug}/${b}`)
    cache.set(k, d)
    return d
  },
  news() {
    return getJSON('/api/news')
  },
  papers() {
    return getJSON('/api/papers')
  },
  methods() {
    return getJSON('/api/methods')
  },
  method(slug) {
    return getJSON('/api/methods/' + slug)
  },
  generate(body) {
    return postJSON('/api/ai/generate', body, 180000)
  },
  askSync(body) {
    return postJSON('/api/ai/ask_sync', body, 180000)
  },
}

/**
 * 流式问 AI：
 *  H5 走 /api/ai/ask（SSE）；小程序不支持 fetch 流，自动改用 /api/ai/ask_sync 一次性返回。
 * 回调：onReasoning(增量) / onContent(增量) / onDone() / onError(msg)
 */
export async function aiAsk(payload, cb) {
  // #ifdef H5
  try {
    const resp = await fetch(BASE + '/api/ai/ask', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    })
    if (!resp.ok) {
      let msg = 'HTTP ' + resp.status
      try {
        const j = await resp.json()
        if (j && j.error) msg = j.error
      } catch (e) { /* ignore */ }
      cb.onError && cb.onError(msg)
      return
    }
    const reader = resp.body.getReader()
    const dec = new TextDecoder('utf-8')
    let buf = ''
    let done = false
    while (!done) {
      const r = await reader.read()
      if (r.done) break
      buf += dec.decode(r.value, { stream: true })
      let idx
      while ((idx = buf.indexOf('\n\n')) >= 0) {
        const chunk = buf.slice(0, idx)
        buf = buf.slice(idx + 2)
        for (const line of chunk.split('\n')) {
          if (!line.startsWith('data:')) continue
          const d = line.slice(5).trim()
          if (!d) continue
          if (d === '[DONE]') { done = true; break }
          try {
            const j = JSON.parse(d)
            if (j.error) cb.onError && cb.onError(j.error)
            else if (j.c || j.r) cb.onDelta && cb.onDelta(j)
          } catch (e) { /* 忽略坏行 */ }
        }
        if (done) break
      }
    }
    cb.onDone && cb.onDone()
  } catch (e) {
    cb.onError && cb.onError(e.message || String(e))
  }
  // #endif
  // #ifndef H5
  try {
    const res = await api.askSync(payload)
    if (res && res.ok) {
      cb.onDelta && cb.onDelta({ r: res.reasoning || '', c: res.content || '' })
      cb.onDone && cb.onDone()
    } else {
      cb.onError && cb.onError((res && res.error) || 'AI 请求失败')
    }
  } catch (e) {
    cb.onError && cb.onError(e.message || String(e))
  }
  // #endif
}
