<template>
  <view class="page">
    <view class="hero">
      <view class="eyebrow">公务员 · 事业单位 · 行测</view>
      <view class="h1">把真题练成手感</view>
      <view class="muted mt8" v-if="meta">{{ nf(meta.total) }} 道行测真题 · {{ meta.papers }} 套试卷 · 带解析与 AI 讲题</view>
      <view class="row wrap mt24">
        <view class="btn primary" @tap="goPractice">开始刷题</view>
        <view class="btn" style="margin-left:16rpx" @tap="goPapers">今日一卷</view>
        <view class="btn ghost" style="margin-left:16rpx" @tap="goAI">AI 出题</view>
      </view>
    </view>

    <view class="stats" v-if="meta">
      <view class="stat"><view class="num">{{ nf(meta.total) }}</view><view class="muted small">道真题</view></view>
      <view class="stat"><view class="num">{{ meta.papers }}</view><view class="muted small">套试卷</view></view>
      <view class="stat"><view class="num">{{ meta.modules.length }}</view><view class="muted small">大模块</view></view>
      <view class="stat"><view class="num small-num">{{ meta.years[0] }}–{{ meta.years[meta.years.length - 1] }}</view><view class="muted small">年份</view></view>
    </view>

    <view class="h2">按模块练习</view>
    <view class="card" style="padding: 8rpx 28rpx">
      <view class="list-row mod-row" v-for="m in (meta ? meta.modules : [])" :key="m.slug" @tap="goModule(m)">
        <view class="grow">
          <view class="bold" style="font-size: 32rpx">{{ m.name }}</view>
          <view class="muted small mt8">{{ nf(m.count) }} 题 · {{ catText(m) }}</view>
        </view>
        <text class="arrow">›</text>
      </view>
    </view>

    <view class="card link-card" @tap="goMethods">
      <view class="row between">
        <view class="grow">
          <view class="bold">花生十三方法库</view>
          <view class="muted small mt8">资料分析速算协议（415 / 假设分配 / 截位直除）、各模块方法、时间分配与复盘</view>
        </view>
        <text class="arrow">›</text>
      </view>
    </view>

    <view class="row between" style="margin-top: 28rpx">
      <view class="h2" style="margin: 0">最新招考资讯</view>
      <view class="muted" @tap="goNews">全部 ›</view>
    </view>
    <view class="card" v-if="newsItems.length">
      <view class="news-row" v-for="it in newsItems" :key="it.url" @tap="openLink(it.url)">
        <view class="muted small">{{ it.date || '——' }} · {{ it.source }}</view>
        <view class="news-title">{{ it.title }}</view>
      </view>
    </view>
    <view class="card empty" v-else>公告数据加载中…</view>

    <view class="note muted small">
      题库来自 GongkaoNaoku / ERRRC xingcezhenti，仅限个人学习。
    </view>
  </view>
</template>

<script setup>
import { ref } from 'vue'
import { onLoad, onShow } from '@dcloudio/uni-app'
import { api } from '../../api.js'
import { nf } from '../../util.js'
import { setPrefilter } from '../../store.js'

const meta = ref(null)
const newsItems = ref([])

onLoad(async () => {
  try { meta.value = await api.meta() } catch (e) { console.error(e) }
})
onShow(async () => {
  try {
    const n = await api.news()
    newsItems.value = (n.items || []).slice(0, 3)
  } catch (e) { /* ignore */ }
})

function catText(m) {
  return (m.categories || []).slice(0, 3).map((c) => c.name).join(' · ')
}
function goPractice() {
  uni.switchTab({ url: '/pages/practice/setup' })
}
function goPapers() {
  uni.switchTab({ url: '/pages/papers/index' })
}
function goAI() {
  uni.navigateTo({ url: '/pages/ai/index' })
}
function goMethods() {
  uni.switchTab({ url: '/pages/methods/index' })
}
function goNews() {
  uni.navigateTo({ url: '/pages/news/index' })
}
function goModule(m) {
  setPrefilter(m.slug)
  uni.switchTab({ url: '/pages/practice/setup' })
}
function openLink(url) {
  // #ifdef H5
  window.open(url, '_blank')
  // #endif
  // #ifndef H5
  uni.setClipboardData({
    data: url,
    success: () => uni.showToast({ title: '链接已复制，请到浏览器打开', icon: 'none' }),
  })
  // #endif
}
</script>

<style scoped>
.hero { padding: 36rpx 0 12rpx; }
.eyebrow { font-size: 24rpx; color: #c2703d; letter-spacing: 4rpx; margin-bottom: 12rpx; }
.stats { display: flex; gap: 16rpx; margin: 28rpx 0 8rpx; }
.stat {
  flex: 1; background: #fff; border: 1rpx solid #e2dbcd; border-radius: 20rpx;
  padding: 20rpx 16rpx; text-align: center;
}
.num { font-size: 36rpx; font-weight: 700; color: #123a5e; line-height: 1.3; }
.num.small-num { font-size: 26rpx; padding: 6rpx 0 4rpx; }
.news-row { padding: 18rpx 0; border-bottom: 1rpx solid #ece6d9; }
.news-row:last-child { border-bottom: none; }
.news-title { font-size: 30rpx; font-weight: 600; line-height: 1.5; margin-top: 4rpx; }
.note { margin-top: 30rpx; text-align: center; }
</style>
