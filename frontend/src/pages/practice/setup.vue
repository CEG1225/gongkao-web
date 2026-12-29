<template>
  <view class="page">
    <view class="h2" style="margin-top: 8rpx">刷题</view>
    <view class="muted">按条件抽一组题，答题后立刻看解析，还能让 AI 讲讲这道题</view>

    <view class="card mt24" v-if="hasSession" @tap="continueSession">
      <view class="row between">
        <view>
          <view class="bold">继续上次练习</view>
          <view class="muted small mt8">第 {{ sessionInfo.idx + 1 }} / {{ sessionInfo.total }} 题</view>
        </view>
        <view class="btn sm primary">继续</view>
      </view>
    </view>

    <view class="card mt24" v-if="meta">
      <view class="muted small">模块</view>
      <view class="row wrap chips">
        <view class="chip" :class="{ on: mod === '' }" @tap="pickMod('')">全部模块</view>
        <view class="chip" :class="{ on: mod === m.slug }" v-for="m in meta.modules" :key="m.slug" @tap="pickMod(m.slug)">{{ m.name }}</view>
      </view>

      <view class="field">
        <view class="muted small">题型</view>
        <picker mode="selector" :range="catNames" :value="catIdx" :disabled="!mod" @change="onCat">
          <view class="picker-val">{{ catNames[catIdx] }} ▾</view>
        </picker>
      </view>

      <view class="field">
        <view class="muted small">年份</view>
        <picker mode="selector" :range="yearNames" :value="yearIdx" @change="onYear">
          <view class="picker-val">{{ yearNames[yearIdx] }} ▾</view>
        </picker>
      </view>

      <view class="field">
        <view class="muted small">地区</view>
        <picker mode="selector" :range="regionNames" :value="regionIdx" @change="onRegion">
          <view class="picker-val">{{ regionNames[regionIdx] }} ▾</view>
        </picker>
      </view>

      <view class="row gap">
        <view class="field grow">
          <view class="muted small">题量</view>
          <picker mode="selector" :range="countNames" :value="countIdx" @change="onCount">
            <view class="picker-val">{{ countNames[countIdx] }} ▾</view>
          </picker>
        </view>
        <view class="field grow">
          <view class="muted small">顺序</view>
          <picker mode="selector" :range="orderNames" :value="orderIdx" @change="onOrder">
            <view class="picker-val">{{ orderNames[orderIdx] }} ▾</view>
          </picker>
        </view>
      </view>

      <view class="row between mt24">
        <view>排除标注「疑点」的题</view>
        <switch :checked="hideDoubt" color="#123a5e" @change="onDoubt" />
      </view>

      <view class="btn primary block mt24" @tap="start">开始练习</view>
    </view>

    <view class="card empty" v-else>加载题库信息中…</view>
  </view>
</template>

<script setup>
import { computed, ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import { api } from '../../api.js'
import { getFilter, setFilter, loadSession, takePrefilter } from '../../store.js'

const meta = ref(null)
const mod = ref('')
const cat = ref('')
const year = ref('')
const region = ref('')
const count = ref('20')
const order = ref('random')
const hideDoubt = ref(true)

const hasSession = ref(false)
const sessionInfo = ref({ idx: 0, total: 0 })

const countNames = ['10 题', '20 题', '30 题', '50 题']
const countValues = ['10', '20', '30', '50']
const orderNames = ['随机抽题', '年份新 → 旧', '年份旧 → 新']
const orderValues = ['random', 'new', 'old']

const modObj = computed(() => (meta.value ? meta.value.modules.find((x) => x.slug === mod.value) : null))
const catNames = computed(() => {
  const c = modObj.value ? modObj.value.categories.map((x) => x.name) : []
  return ['全部题型'].concat(c)
})
const catIdx = computed(() => {
  if (!cat.value) return 0
  const i = catNames.value.indexOf(cat.value)
  return i < 0 ? 0 : i
})
const yearNames = computed(() => {
  const years = meta.value ? meta.value.years.slice().reverse() : []
  return ['不限年份', '近 3 年', '近 5 年'].concat(years.map((y) => y + ' 年'))
})
const yearIdx = computed(() => {
  if (!year.value) return 0
  if (year.value === 'r3') return 1
  if (year.value === 'r5') return 2
  const i = yearNames.value.indexOf(year.value + ' 年')
  return i < 0 ? 0 : i
})
const regionNames = computed(() => ['不限地区'].concat(meta.value ? meta.value.regions : []))
const regionIdx = computed(() => {
  const i = regionNames.value.indexOf(region.value || '不限地区')
  return i < 0 ? 0 : i
})
const countIdx = computed(() => Math.max(0, countValues.indexOf(count.value)))
const orderIdx = computed(() => Math.max(0, orderValues.indexOf(order.value)))

function applyFilter(f) {
  mod.value = f.mod || ''
  cat.value = f.cat || ''
  year.value = f.year || ''
  region.value = f.region || ''
  count.value = f.count || '20'
  order.value = f.order || 'random'
  hideDoubt.value = f.hideDoubt !== false
  if (f.cat && !(modObj.value && modObj.value.categories.some((c) => c.name === f.cat))) cat.value = ''
}

onShow(async () => {
  if (!meta.value) {
    try {
      meta.value = await api.meta()
      applyFilter(getFilter())
    } catch (e) {
      uni.showToast({ title: '加载失败：' + (e.message || ''), icon: 'none' })
    }
  }
  const pre = takePrefilter()
  if (pre) {
    mod.value = pre
    cat.value = ''
  }
  const s = loadSession()
  if (s && s.refs && s.refs.length) {
    hasSession.value = true
    sessionInfo.value = { idx: s.idx || 0, total: s.refs.length }
  } else {
    hasSession.value = false
  }
})

function pickMod(slug) {
  if (mod.value !== slug) cat.value = ''
  mod.value = slug
}
function onCat(e) {
  const i = Number(e.detail.value)
  cat.value = i > 0 ? catNames.value[i] : ''
}
function onYear(e) {
  const i = Number(e.detail.value)
  if (i === 0) year.value = ''
  else if (i === 1) year.value = 'r3'
  else if (i === 2) year.value = 'r5'
  else {
    const idx = i - 3
    year.value = String(meta.value.years.slice().reverse()[idx])
  }
}
function onRegion(e) {
  const i = Number(e.detail.value)
  region.value = i > 0 ? regionNames.value[i] : ''
}
function onCount(e) {
  count.value = countValues[Number(e.detail.value)] || '20'
}
function onOrder(e) {
  order.value = orderValues[Number(e.detail.value)] || 'random'
}
function onDoubt(e) {
  hideDoubt.value = e.detail.value
}

function continueSession() {
  uni.navigateTo({ url: '/pages/practice/quiz' })
}

async function start() {
  const m = meta.value
  if (!m) return
  setFilter({
    mod: mod.value, cat: cat.value, year: year.value, region: region.value,
    count: count.value, order: order.value, hideDoubt: hideDoubt.value,
  })
  const slugs = mod.value ? [mod.value] : m.modules.map((x) => x.slug)
  uni.showLoading({ title: '抽题中…', mask: true })
  try {
    const idxs = await Promise.all(slugs.map((s) => api.moduleIndex(s)))
    const maxYear = Math.max.apply(null, m.years.map(Number))
    let ymin = null
    if (year.value === 'r3') ymin = maxYear - 2
    else if (year.value === 'r5') ymin = maxYear - 4

    const pool = []
    for (const d of idxs) {
      for (const it of d.items) {
        if (cat.value && it.c !== cat.value) continue
        if (ymin != null && Number(it.y || 0) < ymin) continue
        if (year.value && year.value !== 'r3' && year.value !== 'r5' && it.y !== year.value) continue
        if (region.value && it.r !== region.value) continue
        if (hideDoubt.value && it.d) continue
        pool.push({ s: d.slug, m: d.module, b: it.b, i: it.i, q: it.q, y: it.y, c: it.c, t: it.t })
      }
    }
    if (!pool.length) {
      uni.hideLoading()
      uni.showToast({ title: '这个条件下没有题目，换个筛选试试', icon: 'none' })
      return
    }
    if (order.value === 'random') {
      for (let i = pool.length - 1; i > 0; i--) {
        const j = Math.floor(Math.random() * (i + 1))
        const t = pool[i]; pool[i] = pool[j]; pool[j] = t
      }
    } else if (order.value === 'new') {
      pool.sort((a, b) => Number(b.y || 0) - Number(a.y || 0))
    } else {
      pool.sort((a, b) => Number(a.y || 0) - Number(b.y || 0))
    }
    const n = Math.min(Number(count.value) || 20, pool.length)
    const refs = pool.slice(0, n)
    uni.setStorageSync('gongkao_session', { refs, idx: 0, ans: {}, startedAt: Date.now() })
    uni.hideLoading()
    uni.navigateTo({ url: '/pages/practice/quiz' })
  } catch (e) {
    uni.hideLoading()
    uni.showToast({ title: '加载失败：' + (e.message || ''), icon: 'none' })
  }
}
</script>

<style scoped>
.chips { margin-top: 10rpx; }
.chip {
  padding: 10rpx 22rpx; border-radius: 999rpx; border: 1rpx solid #cfc5b0;
  background: #faf7f1; margin: 0 12rpx 12rpx 0; font-size: 26rpx;
}
.chip.on { background: #123a5e; border-color: #123a5e; color: #fff; }
.field { margin-top: 24rpx; }
.picker-val {
  margin-top: 8rpx; padding: 16rpx 20rpx; border-radius: 14rpx;
  border: 1rpx solid #cfc5b0; background: #faf7f1; font-size: 28rpx;
}
.row.gap { display: flex; gap: 20rpx; }
</style>
