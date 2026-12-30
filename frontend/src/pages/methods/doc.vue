<template>
  <view class="page">
    <view class="doc-head" v-if="title">
      <view class="tag acc">{{ group }}</view>
      <view class="h1 doc-title">{{ title }}</view>
    </view>
    <view class="card" v-if="html">
      <rich-text :nodes="html"></rich-text>
    </view>
    <view class="card empty" v-else>{{ loading ? '加载中…' : '没有找到这份方法文档' }}</view>
    <view class="note muted small" v-if="html">
      内容来自 huasheng13-skill（MIT，基于花生十三公开教学体系整理），仅供个人学习。
    </view>
  </view>
</template>

<script setup>
import { ref } from 'vue'
import { onLoad } from '@dcloudio/uni-app'
import { api } from '../../api.js'
import { mdToHtml } from '../../util.js'

const title = ref('')
const group = ref('')
const html = ref('')
const loading = ref(true)

onLoad(async (opt) => {
  const slug = (opt && opt.slug) || ''
  if (!slug) { loading.value = false; return }
  try {
    const res = await api.method(slug)
    title.value = res.title || slug
    group.value = res.group || ''
    html.value = mdToHtml(res.content || '')
    uni.setNavigationBarTitle({ title: res.title || '方法文档' })
  } catch (e) {
    uni.showToast({ title: '加载失败：' + (e.message || ''), icon: 'none' })
  } finally {
    loading.value = false
  }
})
</script>

<style scoped>
.doc-head { margin: 8rpx 0 18rpx; }
.doc-title { margin-top: 10rpx; font-size: 40rpx; }
.card { line-height: 1.75; font-size: 28rpx; }
.note { margin-top: 20rpx; text-align: center; }
</style>
