<template>
  <view class="page">
    <view class="h2" style="margin-top: 8rpx">我的</view>

    <view class="card stat-card">
      <view class="s-item"><view class="s-num">{{ st.answered }}</view><view class="muted small">已做题</view></view>
      <view class="s-item"><view class="s-num">{{ st.rate }}%</view><view class="muted small">正确率</view></view>
      <view class="s-item"><view class="s-num">{{ st.wrongCount }}</view><view class="muted small">错题</view></view>
      <view class="s-item"><view class="s-num">{{ st.favCount }}</view><view class="muted small">收藏</view></view>
    </view>

    <view class="row between mt24">
      <view class="tabs row">
        <view class="tab" :class="{ on: tab === 'wrong' }" @tap="tab = 'wrong'">错题本 {{ wrongs.length }}</view>
        <view class="tab" :class="{ on: tab === 'fav' }" @tap="tab = 'fav'">收藏 {{ favs.length }}</view>
      </view>
      <view class="muted small" v-if="(tab === 'wrong' && wrongs.length) || (tab === 'fav' && favs.length)" @tap="clearCurrent">清空</view>
    </view>

    <view class="card mt16" v-if="list.length">
      <view class="list-row" v-for="it in list" :key="it.qid">
        <view class="grow" @tap="redo(it)">
          <view class="q-preview">{{ it.t }}</view>
          <view class="muted small mt8">{{ it.m }}{{ it.c ? ' · ' + it.c : '' }}{{ it.y ? ' · ' + it.y + ' 年' : '' }}</view>
        </view>
        <view class="row side">
          <view class="btn sm primary" @tap.stop="redo(it)">复练</view>
          <view class="btn sm ghost" style="margin-left: 10rpx" @tap.stop="remove(it)">移除</view>
        </view>
      </view>
    </view>
    <view class="card empty" v-else>
      {{ tab === 'wrong' ? '还没有错题，答错的题会自动进来' : '还没有收藏，答题后可以点 ☆ 收藏' }}
    </view>

    <view class="card link-card" @tap="goAI">
      <view class="row between">
        <view>
          <view class="bold">AI 出题</view>
          <view class="muted small mt8">让 AI 按模块现场出 3~10 道新题</view>
        </view>
        <text class="arrow">›</text>
      </view>
    </view>

    <view class="note muted small">
      数据只保存在本机浏览器/小程序本地存储，不上传服务器。
    </view>
  </view>
</template>

<script setup>
import { computed, ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import {
  stats, wrongList, favList, removeWrong, clearWrong, clearFav, saveSession,
} from '../../store.js'

const st = ref({ answered: 0, rate: 0, wrongCount: 0, favCount: 0 })
const wrongs = ref([])
const favs = ref([])
const tab = ref('wrong')

const list = computed(() => (tab.value === 'wrong' ? wrongs.value : favs.value))

function refresh() {
  st.value = stats()
  wrongs.value = wrongList()
  favs.value = favList()
}

onShow(refresh)

function redo(it) {
  if (!it.s) {
    uni.showToast({ title: '缺少题目位置，无法复练', icon: 'none' })
    return
  }
  saveSession({
    refs: [{ s: it.s, b: it.b, i: it.i, q: it.qid, m: it.m, c: it.c, y: it.y, t: it.t }],
    idx: 0, ans: {}, startedAt: Date.now(),
  })
  uni.navigateTo({ url: '/pages/practice/quiz' })
}

function remove(it) {
  if (tab.value === 'wrong') removeWrong(it.qid)
  refresh()
}

function clearCurrent() {
  uni.showModal({
    title: '确认清空',
    content: tab.value === 'wrong' ? '清空全部错题记录？' : '清空全部收藏？',
    success: (res) => {
      if (!res.confirm) return
      if (tab.value === 'wrong') clearWrong()
      else clearFav()
      refresh()
    },
  })
}

function goAI() {
  uni.navigateTo({ url: '/pages/ai/index' })
}
</script>

<style scoped>
.stat-card { display: flex; }
.s-item { flex: 1; text-align: center; }
.s-num { font-size: 44rpx; font-weight: 700; color: #123a5e; line-height: 1.3; }
.tabs { gap: 12rpx; }
.tab {
  padding: 10rpx 24rpx; border-radius: 999rpx; border: 1rpx solid #cfc5b0;
  background: #fff; font-size: 26rpx;
}
.tab.on { background: #123a5e; border-color: #123a5e; color: #fff; }
.q-preview { font-size: 28rpx; line-height: 1.5; }
.side { flex: none; align-items: center; }
.link-card { margin-top: 24rpx; }
.note { margin-top: 24rpx; text-align: center; }
</style>
