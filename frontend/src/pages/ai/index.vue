<template>
  <view class="page">
    <view class="h2" style="margin-top: 8rpx">AI 出题</view>
    <view class="muted">选个模块，让 AI 现场出几道新题，做完直接看 AI 的解析</view>

    <view class="card mt24">
      <view class="muted small">模块</view>
      <view class="row wrap chips">
        <view class="chip" :class="{ on: mod === m }" v-for="m in modules" :key="m" @tap="pickMod(m)">{{ m }}</view>
      </view>
      <view class="row between mt24">
        <view class="muted small">题量</view>
        <view class="row">
          <view class="chip small-chip" :class="{ on: count === c }" v-for="c in [3, 5, 8]" :key="c" @tap="count = c">{{ c }} 题</view>
        </view>
      </view>
      <view class="btn primary block mt24" :class="{ disabled: loading }" @tap="generate">
        {{ loading ? 'AI 出题中…（约 20~60 秒）' : '生成题目' }}
      </view>
      <view v-if="error" class="err mt16">{{ error }}</view>
    </view>

    <view v-for="(q, idx) in qs" :key="q.q" class="card">
      <view class="row wrap qmeta">
        <text class="tag">{{ q.module }}</text>
        <text class="tag" v-if="q.category">{{ q.category }}</text>
        <text class="tag acc">AI 生成</text>
        <text class="tag" v-if="q.kadian">{{ q.kadian }}</text>
      </view>
      <view class="stem"><rich-text :nodes="q.stem" /></view>
      <view class="options">
        <view v-for="o in q.options" :key="o.key" class="opt" :class="optClass(idx, o.key)" @tap="pick(idx, o.key)">
          <view class="opt-key">{{ o.key }}</view>
          <view class="opt-text">{{ o.html }}</view>
        </view>
      </view>
      <view class="actions" v-if="!submitted[idx]">
        <view class="btn primary" :class="{ disabled: !picked[idx] }" @tap="submit(idx)">提交</view>
      </view>
      <view v-if="submitted[idx]">
        <view class="verdict" :class="picked[idx] === q.answer ? 'ok' : 'bad'">
          {{ picked[idx] === q.answer ? '✓ 回答正确' : '✕ 回答错误，你选 ' + picked[idx] }} —— 正确答案 {{ q.answer }}
        </view>
        <view class="exp-block" v-if="q.analysis"><view class="exp-title">解析</view><view class="exp-body">{{ q.analysis }}</view></view>
        <view class="exp-block fast" v-if="q.fastest"><view class="exp-title">⚡ 最快解法</view><view class="exp-body">{{ q.fastest }}</view></view>
        <view class="exp-block warn" v-if="q.pitfalls"><view class="exp-title">⚠ 易错坑</view><view class="exp-body">{{ q.pitfalls }}</view></view>
      </view>
    </view>

    <view class="note muted small">AI 生成的题仅供练习，权威性不如真题；答案由模型给出，可能有误。</view>
  </view>
</template>

<script setup>
import { reactive, ref } from 'vue'
import { api } from '../../api.js'

const modules = ['判断推理', '言语理解与表达', '数量关系', '资料分析', '常识判断', '政治理论']
const mod = ref('判断推理')
const count = ref(5)
const loading = ref(false)
const error = ref('')
const qs = ref([])
const picked = reactive({})
const submitted = reactive({})

function pickMod(m) { mod.value = m }
function pick(i, key) {
  if (submitted[i]) return
  picked[i] = key
}
function submit(i) {
  if (!picked[i] || submitted[i]) return
  submitted[i] = true
}
function optClass(i, key) {
  if (submitted[i]) {
    if (key === qs.value[i].answer) return 'correct'
    if (key === picked[i]) return 'wrong'
    return ''
  }
  return picked[i] === key ? 'selected' : ''
}

async function generate() {
  if (loading.value) return
  loading.value = true
  error.value = ''
  try {
    const res = await api.generate({ module: mod.value, count: count.value })
    if (res && res.ok && res.questions) {
      qs.value = res.questions
      for (const k of Object.keys(picked)) delete picked[k]
      for (const k of Object.keys(submitted)) delete submitted[k]
    } else {
      error.value = (res && res.error) || '生成失败'
    }
  } catch (e) {
    error.value = e.message || String(e)
  } finally {
    loading.value = false
  }
}
</script>

<style scoped>
.chips { margin-top: 10rpx; }
.chip {
  padding: 10rpx 24rpx; border-radius: 999rpx; border: 1rpx solid #cfc5b0;
  background: #faf7f1; margin: 0 12rpx 12rpx 0; font-size: 26rpx;
}
.chip.small-chip { padding: 8rpx 20rpx; }
.chip.on { background: #123a5e; border-color: #123a5e; color: #fff; }
.err { color: #b23a3a; font-size: 26rpx; }
.qmeta { margin-bottom: 10rpx; }
.stem { font-size: 31rpx; line-height: 1.8; }
.options { margin-top: 20rpx; }
.opt {
  display: flex; align-items: flex-start; padding: 16rpx 18rpx;
  border: 1rpx solid #cfc5b0; border-radius: 16rpx; margin-bottom: 12rpx;
}
.opt-key {
  flex: none; width: 44rpx; height: 44rpx; border-radius: 50%; border: 1rpx solid #cfc5b0;
  text-align: center; line-height: 44rpx; font-size: 24rpx; font-weight: 700; background: #faf7f1;
}
.opt-text { flex: 1; margin-left: 16rpx; font-size: 29rpx; line-height: 1.6; }
.opt.selected { border-color: #1b5e93; background: #eef4fa; }
.opt.selected .opt-key { background: #1b5e93; border-color: #1b5e93; color: #fff; }
.opt.correct { border-color: #1e7a4c; background: #e6f4ec; }
.opt.correct .opt-key { background: #1e7a4c; border-color: #1e7a4c; color: #fff; }
.opt.wrong { border-color: #b23a3a; background: #fbeaea; }
.opt.wrong .opt-key { background: #b23a3a; border-color: #b23a3a; color: #fff; }
.actions { margin-top: 12rpx; }
.verdict { margin-top: 16rpx; padding: 14rpx 18rpx; border-radius: 14rpx; font-size: 27rpx; font-weight: 600; }
.verdict.ok { background: #e6f4ec; color: #1e7a4c; }
.verdict.bad { background: #fbeaea; color: #b23a3a; }
.exp-block { border-left: 5rpx solid #cfc5b0; padding-left: 16rpx; margin-top: 18rpx; }
.exp-block.fast { border-color: #c2703d; }
.exp-block.warn { border-color: #b23a3a; }
.exp-title { font-size: 24rpx; color: #6b7785; margin-bottom: 6rpx; }
.exp-body { font-size: 28rpx; line-height: 1.7; }
.note { margin-top: 20rpx; text-align: center; }
</style>
