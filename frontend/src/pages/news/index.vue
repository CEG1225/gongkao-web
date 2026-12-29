<template>
  <view class="page">
    <view class="h2" style="margin-top: 8rpx">招考资讯</view>
    <view class="muted" v-if="data">抓取于 {{ data.fetched_at }} · 共 {{ items.length }} 条</view>

    <view class="card mt24" v-if="items.length">
      <view class="news-row" v-for="it in items" :key="it.url" @tap="openLink(it.url)">
        <view class="row between">
          <text class="muted small">{{ it.date || '——' }}</text>
          <text class="muted small">{{ it.source }}</text>
        </view>
        <view class="news-title">{{ it.title }}</view>
      </view>
    </view>
    <view class="card empty" v-else>{{ loading ? '加载中…' : '暂无公告' }}</view>

    <view class="h2">官方入口</view>
    <view class="portals">
      <view class="portal" v-for="p in portals" :key="p.url" @tap="openLink(p.url)">
        <view class="bold">{{ p.name }}</view>
        <view class="muted small">{{ p.url.replace(/^https?:\/\//, '') }}</view>
      </view>
    </view>

    <view class="note muted small">
      只聚合标题级公告（招聘 / 招录 / 考试录用 / 简章 / 职位表），报名条件与时间节点以官网原文为准。
      县市区公告发布在各自政府网，未逐县抓取。
    </view>
  </view>
</template>

<script setup>
import { ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import { api } from '../../api.js'

const data = ref(null)
const items = ref([])
const portals = ref([])
const loading = ref(false)

onShow(async () => {
  loading.value = true
  try {
    const d = await api.news()
    data.value = d
    items.value = d.items || []
    portals.value = d.portals || []
  } catch (e) {
    uni.showToast({ title: '加载失败：' + (e.message || ''), icon: 'none' })
  } finally {
    loading.value = false
  }
})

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
.news-row { padding: 20rpx 0; border-bottom: 1rpx solid #ece6d9; }
.news-row:last-child { border-bottom: none; }
.news-title { font-size: 30rpx; font-weight: 600; line-height: 1.5; margin-top: 6rpx; }
.portals { display: flex; flex-wrap: wrap; gap: 16rpx; }
.portal {
  width: calc(50% - 8rpx); box-sizing: border-box; background: #fff; border: 1rpx solid #e2dbcd;
  border-radius: 16rpx; padding: 18rpx 20rpx;
}
.note { margin-top: 26rpx; }
</style>
