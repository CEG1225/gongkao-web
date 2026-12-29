// 通用小工具

export function nf(n) {
  return Number(n || 0).toLocaleString('en-US')
}

export function fmtSize(bytes) {
  const n = Number(bytes || 0)
  if (n > 1048576) return (n / 1048576).toFixed(1) + ' MB'
  if (n > 1024) return Math.round(n / 1024) + ' KB'
  return n + ' B'
}

export function pad2(n) {
  return String(n).padStart(2, '0')
}

export function fmtClock(ms) {
  const s = Math.max(0, Math.round(ms / 1000))
  return pad2(Math.floor(s / 60)) + ':' + pad2(s % 60)
}

export function todayStr() {
  const d = new Date()
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`
}

function escHtml(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, (c) => (
    { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]))
}

/** 极简 Markdown → HTML（给 rich-text 显示 AI 回答用） */
export function mdToHtml(text) {
  if (!text) return ''
  const lines = String(text).replace(/\r/g, '').split('\n')
  let html = ''
  let inList = false
  const inline = (s) => escHtml(s)
    .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
    .replace(/`([^`]+)`/g, '<code>$1</code>')
  for (const raw of lines) {
    const line = raw.trimEnd()
    if (!line.trim()) {
      if (inList) { html += '</div>'; inList = false }
      continue
    }
    const m = line.match(/^\s*[-*•]\s+(.*)$/)
    const m2 = line.match(/^\s*(\d+)[.、)]\s+(.*)$/)
    if (m || m2) {
      if (!inList) { html += '<div>'; inList = true }
      html += '<div>• ' + inline(m ? m[1] : m2[2]) + '</div>'
      continue
    }
    if (inList) { html += '</div>'; inList = false }
    const h = line.match(/^#{1,4}\s+(.*)$/)
    if (h) {
      html += '<div style="font-weight:700;margin:6px 0 2px">' + inline(h[1]) + '</div>'
      continue
    }
    html += '<div>' + inline(line) + '</div>'
  }
  if (inList) html += '</div>'
  return html
}

/** 题库里的解析字段：带 HTML 直接返回，纯文本转 mdToHtml */
export function rich(text) {
  if (!text) return ''
  return /<[a-z][\s\S]*>/i.test(text) ? text : mdToHtml(text)
}

export function stripTags(s) {
  return String(s || '').replace(/<[^>]+>/g, '').replace(/\s+/g, ' ').trim()
}
