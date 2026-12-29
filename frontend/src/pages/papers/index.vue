<template>
  <view class="page">
    <view class="h2" style="margin-top: 8rpx">每日职测一卷</view>
    <view class="muted">每天早上 7:30 自动生成一套「山东事业编 · 职测」模拟卷（90 题 / 90 分钟），共 {{ items.length }} 套</view>

    <view class="card mt24" v-if="items.length">
      <view class="list-row paper-row" v-for="it in items" :key="it.name" @tap="openPaper(it)">
        <view class="date-box">
          <view class="d-day">{{ dayOf(it.date) }}</view>
          <view class="d-ym">{{ ymOf(it.date) }}</view>
        </view>
        <view class="grow">
          <view class="bold paper-name">
            {{ it.date === today ? '今日卷 · ' : '' }}{{ it.name.replace(/\.pdf$/i, '') }}
          </view>
          <view class="muted small mt8">{{ it.date || '——' }} · {{ fmtSize(it.size) }}</view>
        </view>
        <view class="btn sm primary">查看</view>
      </view>
    </view>
    <view class="card empty" v-else>{{ loading ? '加载中…' : '还没有生成的试卷' }}</view>

    <view class="note muted small">
      试卷由本机定时任务生成（sd-zhi-ce 项目）。小程序里会先下载再打开；H5 直接在新标签页打开 PDF。
    </view>
  </view>
</template>

<script setup>
import { ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import { api, apiBase } from '../../api.js'
import { fmtSize, todayStr } from '../../util.js'

const items = ref([])
const loading = ref(false)
const today = todayStr()

onShow(async () => {
  loading.value = true
  try {
    const d = await api.papers()
    items.value = d.items || []
  } catch (e) {
    uni.showToast({ title: '加载失败：' + (e.message || ''), icon: 'none' })
  } finally {
    loading.value = false
  }
})

function dayOf(date) {
  const m = String(date || '').match(/(\d{4})-(\d{2})-(\d{2})/)
  return m ? m[3] : '--'
}
function ymOf(date) {
  const m = String(date || '').match(/(\d{4})-(\d{2})-(\d{2})/)
  return m ? m[1] + '.' + m[2] : ''
}

function openPaper(it) {
  const url = apiBase() + it.url
  // #ifdef H5
  window.open(url, '_blank')
  // #endif
  // #ifndef H5
  uni.showLoading({ title: '下载试卷…' })
  uni.downloadFile({
    url,
    success: (res) => {
      uni.hideLoading()
      if (res.statusCode === 200) {
        uni.openDocument({
          filePath: res.tempFilePath,
          fileType: 'pdf',
          showMenu: true,
          fail: () => uni.showToast({ title: '打开 PDF 失败', icon: 'none' }),
        })
      } else {
        uni.showToast({ title: '下载失败 HTTP ' + res.statusCode, icon: 'none' })
      }
    },
    fail: () => {
      uni.hideLoading()
      uni.showToast({ title: '下载失败', icon: 'none' })
    },
  })
  // #endif
}
</script>

<style scoped>
.paper-row { align-items: center; }
.date-box {
  flex: none; width: 96rpx; text-align: center; background: #faf7f1;
  border: 1rpx solid #e2dbcd; border-radius: 14rpx; padding: 8rpx 0; margin-right: 20rpx;
}
.d-day { font-size: 38rpx; font-weight: 700; color: #123a5e; line-height: 1.2; }
.d-ym { font-size: 20rpx; color: #6b7785; }
.paper-name { font-size: 28rpx; line-height: 1.4; }
.note { margin-top: 24rpx; }
</style>
