<template>
  <view class="page">
    <!-- 加载中 -->
    <view v-if="!session" class="card empty">正在初始化…</view>

    <!-- 成绩页 -->
    <view v-else-if="finished" class="card finish">
      <view class="score">{{ score }}<text class="score-unit"> 分</text></view>
      <view class="muted mt8">共 {{ session.refs.length }} 题 · 答对 {{ okCount }} · 答错 {{ badCount }} · 用时 {{ used }}</view>
      <view class="row wrap" style="justify-content: center; margin-top: 32rpx">
        <view class="btn primary" @tap="again">再来一组</view>
        <view class="btn" style="margin-left: 16rpx" @tap="goWrong">错题本</view>
        <view class="btn ghost" style="margin-left: 16rpx" @tap="backToSetup">返回</view>
      </view>
    </view>

    <!-- 答题 -->
    <view v-else>
      <view class="row between quiz-head">
        <view class="muted">第 <text class="bold">{{ session.idx + 1 }}</text> / {{ session.refs.length }} 题</view>
        <view class="row">
          <text class="tag ok">✓ {{ okCount }}</text>
          <text class="tag warn">✕ {{ badCount }}</text>
          <text class="end-link" @tap="exitPractice">结束</text>
        </view>
      </view>
      <view class="progress"><view class="progress-i" :style="{ width: pct + '%' }"></view></view>

      <view class="card" v-if="q">
        <view class="row wrap qmeta">
          <text class="tag">{{ q.module }}</text>
          <text class="tag" v-if="q.category">{{ q.category }}</text>
          <text class="tag" v-if="q.year">{{ q.year }} 年</text>
          <text class="tag" v-if="q.region">{{ q.region }}</text>
          <text class="tag warn" v-if="q.doubt">疑点</text>
          <text class="tag acc" v-if="q.ai">AI 生成</text>
        </view>
        <view class="paper muted small" v-if="q.paper">{{ q.paper }}</view>

        <view v-if="hasMaterial" class="material">
          <view class="material-head" @tap="showMaterial = !showMaterial">
            {{ q.module === '资料分析' ? '材料（本组题共用）' : '同组材料' }}
            <text class="muted"> {{ showMaterial ? '收起 ▴' : '展开 ▾' }}</text>
          </view>
          <view v-if="showMaterial" class="material-body">
            <rich-text :nodes="fixHtml(q.material)" />
          </view>
        </view>

        <view class="stem">
          <rich-text :nodes="fixHtml(q.stem)" />
        </view>

        <view class="options">
          <view v-for="o in q.options" :key="o.key" class="opt" :class="optClass(o.key)" @tap="pick(o.key)">
            <view class="opt-key">{{ o.key }}</view>
            <view class="opt-text" v-if="optHasText(o)">
              <rich-text :nodes="fixHtml(o.html)" />
            </view>
          </view>
        </view>

        <view v-if="answered" class="verdict" :class="answered.ok ? 'ok' : 'bad'">
          <text v-if="answered.ok">✓ 回答正确 —— 答案 {{ q.answer }}</text>
          <text v-else>✕ 回答错误 —— 你选 {{ answered.pick }}，正确答案是 {{ q.answer }}</text>
        </view>

        <view class="actions" v-if="!answered">
          <view class="btn primary" :class="{ disabled: !picked }" @tap="submit">提交答案</view>
          <view class="btn ghost" style="margin-left: 16rpx" @tap="skip">跳过</view>
        </view>

        <view v-if="answered" class="explain">
          <view class="exp-block answer">
            <view class="exp-title">答案</view>
            <view class="exp-body ans-bold">{{ q.answer }}</view>
          </view>
          <view class="exp-block" v-if="q.analysis">
            <view class="exp-title">解析</view>
            <view class="exp-body"><rich-text :nodes="fixHtml(q.analysis)" /></view>
          </view>
          <view class="exp-block fast" v-if="q.fastest">
            <view class="exp-title">⚡ 最快解法</view>
            <view class="exp-body"><rich-text :nodes="mdToHtml(q.fastest)" /></view>
          </view>
          <view class="exp-block warn" v-if="q.pitfalls">
            <view class="exp-title">⚠ 易错坑</view>
            <view class="exp-body"><rich-text :nodes="mdToHtml(q.pitfalls)" /></view>
          </view>
          <view class="exp-block" v-if="q.mother">
            <view class="exp-title">🧩 母题 / 口诀</view>
            <view class="exp-body"><rich-text :nodes="mdToHtml(q.mother)" /></view>
          </view>
          <view class="exp-block" v-if="q.reasoning">
            <view class="exp-title">🧭 审题路径</view>
            <view class="exp-body"><rich-text :nodes="mdToHtml(q.reasoning)" /></view>
          </view>
          <view class="exp-block" v-if="q.kadian">
            <view class="exp-title">考点</view>
            <view class="exp-body">{{ q.kadian }}</view>
          </view>
        </view>

        <view class="actions" v-if="answered">
          <view class="btn primary" @tap="next">{{ isLast ? '完成练习' : '下一题 →' }}</view>
          <view class="btn" style="margin-left: 16rpx" @tap="toggleFavNow">{{ fav ? '★ 已收藏' : '☆ 收藏' }}</view>
        </view>

        <!-- AI 讲题 -->
        <view v-if="answered" class="ai-box">
          <view class="row between">
            <view class="ai-title">🤖 AI 讲题 · 花生十三体系</view>
            <view class="btn sm accent" @tap="askExplain">{{ aiContent || aiLoading ? '再讲一遍' : 'AI 讲讲这道题' }}</view>
          </view>
          <view v-if="aiError" class="ai-error">{{ aiError }}</view>
          <view v-if="aiReasoning" class="ai-reason">
            <view class="muted small" @tap="showReason = !showReason">思考过程 {{ showReason ? '▴' : '▾' }}</view>
            <view v-if="showReason" class="small muted ai-reason-body">{{ aiReasoning }}</view>
          </view>
          <view v-if="aiContent" class="ai-content">
            <rich-text :nodes="mdToHtml(aiContent)" />
          </view>
          <view v-if="aiLoading && !aiContent" class="muted small mt8">AI 思考中…</view>
          <view class="row ai-input-row" v-if="aiContent || aiError">
            <input class="ai-input grow" v-model="aiQuestion" placeholder="继续追问，比如「B 为什么不对？」" confirm-type="send" @confirm="sendFollow" />
            <view class="btn sm primary" style="margin-left: 12rpx" @tap="sendFollow">问</view>
          </view>
        </view>
      </view>
      <view class="card empty" v-else>正在加载题目…</view>
    </view>
  </view>
</template>

<script setup>
import { computed, ref } from 'vue'
import { onLoad } from '@dcloudio/uni-app'
import { api, apiBase, aiAsk } from '../../api.js'
import { mdToHtml, rich, fmtClock } from '../../util.js'
import {
  loadSession, saveSession, clearSession, recordAnswer, toggleFav, isFav,
} from '../../store.js'

const session = ref(null)
const q = ref(null)
const picked = ref('')
const showMaterial = ref(false)
const fav = ref(false)
const now = ref(Date.now())

// AI 状态
const aiLoading = ref(false)
const aiContent = ref('')
const aiReasoning = ref('')
const aiError = ref('')
const aiQuestion = ref('')
const aiHistory = ref([])
const showReason = ref(false)

const answered = computed(() => {
  const s = session.value
  if (!s || !s.ans) return null
  return s.ans[s.idx] || null
})
const finished = computed(() => !!session.value && session.value.idx >= session.value.refs.length)
const okCount = computed(() => Object.values((session.value && session.value.ans) || {}).filter((x) => x.ok).length)
const badCount = computed(() => Object.values((session.value && session.value.ans) || {}).filter((x) => !x.ok).length)
const pct = computed(() => {
  if (!session.value) return 0
  const n = session.value.refs.length || 1
  return Math.round((session.value.idx / n) * 100)
})
const isLast = computed(() => !!session.value && session.value.idx + 1 >= session.value.refs.length)
const score = computed(() => {
  if (!session.value) return 0
  const total = session.value.refs.length || 1
  return Math.round((okCount.value / total) * 100)
})
const used = computed(() => {
  if (!session.value || !session.value.startedAt) return '--:--'
  return fmtClock((finished.value ? session.value.finishedAt || Date.now() : Date.now()) - session.value.startedAt)
})

const hasMaterial = computed(() => {
  const x = q.value
  return !!x && !!x.material && (x.module === '资料分析' || !!x.material_ref)
})

onLoad(async () => {
  const s = loadSession()
  if (!s) {
    uni.showToast({ title: '没有进行中的练习', icon: 'none' })
    setTimeout(() => uni.navigateBack(), 600)
    return
  }
  session.value = s
  await loadQuestion()
})

function fixHtml(html) {
  if (!html) return ''
  // H5 在 hash 路由下，rich-text 里的相对图片路径会被解析成 /pages/xxx/images/...，
  // 小程序里也需要绝对地址；所以统一补成「接口根 + /images/」。
  const prefix = apiBase() || ''
  return String(html)
    .replace(/src="images\//g, 'src="' + prefix + '/images/')
    // 题库里图片写死了 600px 宽，手机屏会撑破：去掉宽高属性，改成自适应
    .replace(/<img\b([^>]*?)\s*\/?>/gi, (m, a) => {
      const cleaned = String(a).replace(/\s(?:width|height)="[^"]*"/gi, '')
      return '<img' + cleaned + ' style="max-width:100%;height:auto" />'
    })
}

async function loadQuestion() {
  const s = session.value
  if (!s || s.idx >= s.refs.length) {
    q.value = null
    return
  }
  const ref0 = s.refs[s.idx]
  q.value = null
  picked.value = ''
  resetAi()
  try {
    const blk = await api.block(ref0.s, ref0.b)
    let item = blk[ref0.i]
    if (!item || item.q !== ref0.q) item = blk.find((x) => x.q === ref0.q)
    if (!item) {
      uni.showToast({ title: '题目数据缺失', icon: 'none' })
      return
    }
    q.value = item
    const a = s.ans && s.ans[s.idx]
    if (a) picked.value = a.pick
    fav.value = isFav(item.q)
    showMaterial.value = item.module === '资料分析'
  } catch (e) {
    uni.showToast({ title: '加载失败：' + (e.message || ''), icon: 'none' })
  }
}

function resetAi() {
  aiLoading.value = false
  aiContent.value = ''
  aiReasoning.value = ''
  aiError.value = ''
  aiQuestion.value = ''
  aiHistory.value = []
  showReason.value = false
}

function optHasText(o) {
  const t = String(o.html || '').trim()
  return !!t && t !== o.key
}
function optClass(key) {
  const a = answered.value
  if (a) {
    if (key === q.value.answer) return 'correct'
    if (key === a.pick) return 'wrong'
    return ''
  }
  return picked.value === key ? 'selected' : ''
}

function pick(key) {
  if (answered.value) return
  picked.value = key
}

function submit() {
  if (!picked.value || answered.value || !q.value) return
  const ok = picked.value === q.value.answer
  const s = session.value
  const nextAns = Object.assign({}, s.ans || {})
  nextAns[s.idx] = { pick: picked.value, ok }
  s.ans = nextAns
  saveSession(s)
  recordAnswer(q.value, s.refs[s.idx], ok)
}

function skip() {
  advance()
}

function next() {
  advance()
}

function advance() {
  const s = session.value
  if (!s) return
  const n = s.idx + 1
  if (n >= s.refs.length) {
    s.idx = n
    s.finishedAt = Date.now()
    saveSession(s)
    return
  }
  s.idx = n
  saveSession(s)
  loadQuestion()
}

function exitPractice() {
  uni.showModal({
    title: '结束练习',
    content: '已答的记录会保留（错题本 / 记录），未答的之后可以从「继续上次练习」接着做。',
    success: (res) => {
      if (res.confirm) uni.navigateBack()
    },
  })
}

function backToSetup() {
  uni.navigateBack()
}

function again() {
  clearSession()
  session.value = null
  uni.navigateBack()
}

function goWrong() {
  clearSession()
  uni.switchTab({ url: '/pages/mine/index' })
}

function toggleFavNow() {
  if (!q.value) return
  fav.value = toggleFav(q.value, session.value.refs[session.value.idx])
}

// ---------------- AI 讲题 ----------------
async function runAi(promptText) {
  if (aiLoading.value || !q.value) return
  aiLoading.value = true
  aiError.value = ''
  aiReasoning.value = ''
  aiContent.value = ''
  showReason.value = false
  const history = aiHistory.value.slice()
  let rBuf = ''
  let cBuf = ''
  const usedPrompt = promptText || '请讲一下这道题：关键步骤是什么、为什么选这个答案、最容易错在哪里。'
  await aiAsk({ question: q.value, prompt: promptText || '', history }, {
    onDelta: (d) => {
      if (d.r) { rBuf += d.r; aiReasoning.value = rBuf }
      if (d.c) { cBuf += d.c; aiContent.value = cBuf }
    },
    onDone: () => {
      aiLoading.value = false
      if (cBuf) {
        aiHistory.value.push({ role: 'user', content: usedPrompt })
        aiHistory.value.push({ role: 'assistant', content: cBuf })
        if (aiHistory.value.length > 8) aiHistory.value = aiHistory.value.slice(-8)
      }
    },
    onError: (msg) => {
      aiLoading.value = false
      aiError.value = msg || 'AI 请求失败'
    },
  })
}

function askExplain() {
  runAi('')
}
function sendFollow() {
  const t = (aiQuestion.value || '').trim()
  if (!t) return
  aiQuestion.value = ''
  runAi(t)
}
</script>

<style scoped>
.quiz-head { margin-bottom: 14rpx; }
.end-link { margin-left: 16rpx; color: #6b7785; font-size: 26rpx; padding: 6rpx 10rpx; }
.progress { height: 10rpx; background: #ece6d9; border-radius: 999rpx; overflow: hidden; margin-bottom: 20rpx; }
.progress-i { height: 100%; background: linear-gradient(90deg, #1b5e93, #c2703d); }

.qmeta { margin-bottom: 8rpx; }
.paper { margin-bottom: 12rpx; }

.material { background: #faf7f1; border: 1rpx dashed #cfc5b0; border-radius: 14rpx; padding: 16rpx 18rpx; margin: 14rpx 0; }
.material-head { font-size: 26rpx; color: #3a4756; }
.material-body { margin-top: 12rpx; font-size: 28rpx; line-height: 1.75; }

.stem { font-size: 32rpx; line-height: 1.8; }
.options { margin-top: 24rpx; }
.opt {
  display: flex; align-items: flex-start; padding: 18rpx 20rpx;
  border: 1rpx solid #cfc5b0; border-radius: 16rpx; margin-bottom: 14rpx; background: #fff;
}
.opt-key {
  flex: none; width: 44rpx; height: 44rpx; border-radius: 50%; border: 1rpx solid #cfc5b0;
  text-align: center; line-height: 44rpx; font-size: 24rpx; font-weight: 700; background: #faf7f1; color: #3a4756;
}
.opt-text { flex: 1; min-width: 0; margin-left: 16rpx; font-size: 30rpx; line-height: 1.6; }
.opt.selected { border-color: #1b5e93; background: #eef4fa; }
.opt.selected .opt-key { background: #1b5e93; border-color: #1b5e93; color: #fff; }
.opt.correct { border-color: #1e7a4c; background: #e6f4ec; }
.opt.correct .opt-key { background: #1e7a4c; border-color: #1e7a4c; color: #fff; }
.opt.wrong { border-color: #b23a3a; background: #fbeaea; }
.opt.wrong .opt-key { background: #b23a3a; border-color: #b23a3a; color: #fff; }

.verdict { margin-top: 20rpx; padding: 16rpx 20rpx; border-radius: 14rpx; font-size: 28rpx; font-weight: 600; }
.verdict.ok { background: #e6f4ec; color: #1e7a4c; }
.verdict.bad { background: #fbeaea; color: #b23a3a; }

.actions { display: flex; align-items: center; margin-top: 22rpx; }

.explain { margin-top: 20rpx; }
.exp-block { border-left: 5rpx solid #cfc5b0; padding-left: 18rpx; margin-top: 20rpx; }
.exp-title { font-size: 24rpx; color: #6b7785; letter-spacing: 1rpx; margin-bottom: 6rpx; }
.exp-body { font-size: 29rpx; line-height: 1.75; }
.exp-body.ans-bold { font-size: 34rpx; font-weight: 700; color: #1e7a4c; }
.exp-block.answer { border-color: #1e7a4c; }
.exp-block.fast { border-color: #c2703d; }
.exp-block.fast .exp-body { background: #fbeee2; border-radius: 12rpx; padding: 14rpx 16rpx; }
.exp-block.warn { border-color: #b23a3a; }

.ai-box { margin-top: 30rpx; padding-top: 24rpx; border-top: 1rpx dashed #cfc5b0; }
.ai-title { font-size: 30rpx; font-weight: 700; }
.ai-error { color: #b23a3a; font-size: 26rpx; margin-top: 12rpx; }
.ai-reason { margin-top: 14rpx; }
.ai-reason-body { margin-top: 8rpx; white-space: pre-wrap; background: #f6f3ec; border-radius: 10rpx; padding: 12rpx 14rpx; }
.ai-content { margin-top: 16rpx; font-size: 29rpx; line-height: 1.75; background: #f5f9fd; border-radius: 14rpx; padding: 18rpx 20rpx; }
.ai-input-row { margin-top: 18rpx; }
.ai-input { border: 1rpx solid #cfc5b0; border-radius: 999rpx; padding: 14rpx 22rpx; font-size: 27rpx; height: 64rpx; background: #fff; }

.finish { text-align: center; padding: 50rpx 30rpx; }
.score { font-size: 100rpx; font-weight: 700; color: #123a5e; line-height: 1.1; }
.score-unit { font-size: 34rpx; color: #6b7785; font-weight: 400; }
</style>
