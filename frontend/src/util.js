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

/**
 * 极简 Markdown → HTML（给 rich-text 用）
 * 支持：标题、段落、**粗体**、`代码`、- 列表、1. 列表、表格（转成按行文本，兼容小程序 rich-text）、
 *       ``` 代码块、> 引用、--- 分隔线、[文字](url) 链接（显示文字+地址）
 */
export function mdToHtml(text) {
  if (!text) return ''
  const lines = String(text).replace(/\r/g, '').split('\n')
  const inline = (s) => escHtml(s)
    .replace(/\*\*(.+?)\*\*/g, '<b>$1</b>')
    .replace(/`([^`]+)`/g, '<span style="background:#eee7d8;border-radius:4px;padding:0 4px">$1</span>')
    .replace(/\[([^\]]+)\]\((https?:[^)]+)\)/g, '$1（$2）')

  let html = ''
  let listOpen = false
  let inCode = false
  let codeBuf = []
  let i = 0
  const closeList = () => { if (listOpen) { html += '</div>'; listOpen = false } }

  while (i < lines.length) {
    const raw = lines[i]
    const line = raw.trimEnd()

    if (/^\s*```/.test(line)) {
      if (inCode) {
        html += '<div style="background:#f2efe8;border-radius:8px;padding:8px 10px;margin:8px 0;font-size:24px;white-space:pre-wrap">' +
          escHtml(codeBuf.join('\n')) + '</div>'
        codeBuf = []
        inCode = false
      } else {
        closeList()
        inCode = true
      }
      i += 1
      continue
    }
    if (inCode) { codeBuf.push(raw); i += 1; continue }

    // 表格：本行含 |，下一行是 |---|---| 分隔行
    if (line.includes('|') && i + 1 < lines.length &&
        /^\s*\|?[\s:|-]+\|[\s:|-]*$/.test(lines[i + 1]) && lines[i + 1].includes('-')) {
      closeList()
      const cellsOf = (s) => s.trim().replace(/^\|/, '').replace(/\|$/, '').split('|').map((x) => x.trim())
      const heads = cellsOf(line)
      html += '<div style="margin:10px 0;border:1px solid #e2dbcd;border-radius:10px;overflow:hidden">'
      html += '<div style="background:#f3eee2;padding:6px 10px;font-weight:700;font-size:25px">' + heads.map(inline).join(' ｜ ') + '</div>'
      i += 2
      while (i < lines.length && lines[i].includes('|') && lines[i].trim() !== '') {
        const cs = cellsOf(lines[i])
        html += '<div style="padding:6px 10px;border-top:1px solid #efe9dc;font-size:25px">' + cs.map(inline).join(' ｜ ') + '</div>'
        i += 1
      }
      html += '</div>'
      continue
    }

    const t = line.trim()
    if (!t) { closeList(); i += 1; continue }

    if (/^(---|\*\*\*)\s*$/.test(t)) {
      closeList()
      html += '<div style="height:1px;background:#e2dbcd;margin:14px 0"></div>'
      i += 1
      continue
    }
    const h = t.match(/^(#{1,6})\s+(.*)$/)
    if (h) {
      closeList()
      const lvl = h[1].length
      const size = lvl === 1 ? 40 : lvl === 2 ? 34 : lvl === 3 ? 30 : 27
      html += `<div style="font-size:${size}rpx;font-weight:700;margin:${lvl <= 2 ? 20 : 14}rpx 0 8rpx;line-height:1.4">${inline(h[2])}</div>`
      i += 1
      continue
    }
    if (t.startsWith('>')) {
      closeList()
      html += '<div style="border-left:4px solid #c2703d;padding:2px 0 2px 12px;color:#6b7785;margin:8px 0">' + inline(t.replace(/^>\s?/, '')) + '</div>'
      i += 1
      continue
    }
    const m = t.match(/^[-*•]\s+(.*)$/)
    const m2 = t.match(/^(\d+)[.、)]\s+(.*)$/)
    if (m || m2) {
      if (!listOpen) { html += '<div style="margin:6px 0">'; listOpen = true }
      html += '<div style="padding:2px 0">• ' + inline(m ? m[1] : m2[2]) + '</div>'
      i += 1
      continue
    }
    closeList()
    html += '<div style="margin:6px 0">' + inline(t) + '</div>'
    i += 1
  }
  if (inCode) {
    html += '<div style="background:#f2efe8;border-radius:8px;padding:8px 10px;white-space:pre-wrap">' + escHtml(codeBuf.join('\n')) + '</div>'
  }
  closeList()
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
