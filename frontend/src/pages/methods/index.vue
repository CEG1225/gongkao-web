<template>
  <view class="page">
    <view class="h2" style="margin-top: 8rpx">花生十三方法库</view>
    <view class="muted">先定题型，再选速算，最后动笔。AI 讲题也已按这套体系来讲解。</view>

    <view class="card mt24">
      <view class="card-title">资料分析速算协议 · 先想这一招</view>
      <view class="rule-row" v-for="r in rules" :key="r.k">
        <view class="rule-k">{{ r.k }}</view>
        <view class="rule-v">{{ r.v }}</view>
      </view>
      <view class="muted small mt16">选项定精度：首位不同 → 分母截 2 位；首位同、次位不同 → 截 3 位；前两位同 → 截 4 位或原数。估算能分开选项就停手。</view>
    </view>

    <view class="card">
      <view class="card-title">答题顺序与时间（五模块 120 分钟示例）</view>
      <view class="muted">常识 8 → 资料 25 → 判断 35 → 言语 35 → 数量 12（选做 5~7 题 + 蒙），留 5 分钟涂卡检查。</view>
      <view class="muted small mt8">常识每题 20~30 秒；资料 1.25 分钟；判断 / 言语约 53 秒；超过时限先跳过做标记。</view>
    </view>

    <view class="h2">方法文档 · {{ docs.length }} 篇</view>
    <view v-for="g in groups" :key="g.name" class="card group-card">
      <view class="group-name">{{ g.name }}</view>
      <view class="list-row doc-row" v-for="d in g.docs" :key="d.slug" @tap="openDoc(d)">
        <view class="grow">
          <view class="doc-title">{{ d.title }}</view>
          <view class="muted small mt8">{{ d.slug }} · {{ Math.round((d.size || 0) / 1024) }} KB</view>
        </view>
        <text class="arrow">›</text>
      </view>
    </view>

    <view class="note muted small">
      方法文档来自开源项目 huasheng13-skill（MIT，基于花生十三公开教学体系整理），仅供个人学习。
    </view>
  </view>
</template>

<script setup>
import { computed, ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import { api } from '../../api.js'

const docs = ref([])

const rules = [
  { k: '现期 B + 增长率 R → 增长量 X / 基期 A', v: 'R≥10% 且靠近 a/b → 415 份数法（基期:增长量:现期 = b:a:(a+b)，X=B×a/(a+b)）；R 小或离分数远 → 假设分配；再不行截位直除。' },
  { k: '普通除法（比重 / 平均数 / 增长率）', v: '先拆分（凑 50%、100%、10%），再按选项差距截位直除；小增长率可用化除为乘 A≈B×(1−R)。' },
  { k: '比较比值', v: '先趋势（分子涨得快、分母慢 → 分数变大），一大一小看倍数；增长量比较「大大则大」。' },
  { k: '两期比重 / 比重差', v: '部分R > 整体R → 比重上升；比重差绝对值 < |部分R − 整体R|；精算 = 现期比重×(部分R−整体R)/(1+部分R)。' },
  { k: '整体 = 部分1 + 部分2', v: '盐水思想：整体在两者之间、靠近量大的一侧；十字交叉 量1:量2 = (r−r2):(r1−r)。' },
  { k: '综合分析', v: '先验计算量小的选项，找到结论就停，不逐项精算。' },
  { k: '常见陷阱', v: '时间口径（1—3月 / 3月 / 一季度）、单位（万/亿、%/‰）、百分点≠百分比、是几倍 vs 多几倍、同比/环比、顺差/逆差。' },
]

const GROUP_ORDER = ['资料分析', '数量关系', '言语理解', '判断推理', '常识判断', '申论', '策略与复盘', '教学示例', '其他']

const groups = computed(() => {
  const map = {}
  for (const d of docs.value) {
    const g = d.group || '其他'
    if (!map[g]) map[g] = { name: g, docs: [] }
    map[g].docs.push(d)
  }
  const arr = Object.values(map)
  arr.sort((a, b) => {
    const ia = GROUP_ORDER.indexOf(a.name)
    const ib = GROUP_ORDER.indexOf(b.name)
    return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib)
  })
  return arr
})

onShow(async () => {
  try {
    const res = await api.methods()
    docs.value = (res && res.docs) || []
  } catch (e) {
    uni.showToast({ title: '方法库加载失败：' + (e.message || ''), icon: 'none' })
  }
})

function openDoc(d) {
  uni.navigateTo({ url: '/pages/methods/doc?slug=' + encodeURIComponent(d.slug) })
}
</script>

<style scoped>
.card-title { font-size: 30rpx; font-weight: 700; margin-bottom: 12rpx; }
.rule-row { padding: 12rpx 0; border-bottom: 1rpx solid #efe9dc; }
.rule-row:last-of-type { border-bottom: none; }
.rule-k { font-size: 27rpx; font-weight: 700; color: #123a5e; }
.rule-v { font-size: 26rpx; color: #3a4756; margin-top: 4rpx; line-height: 1.6; }
.group-card { padding: 8rpx 28rpx 12rpx; }
.group-name { font-size: 28rpx; font-weight: 700; color: #c2703d; margin-top: 16rpx; }
.doc-row { padding: 16rpx 0; }
.doc-title { font-size: 29rpx; line-height: 1.4; }
.note { margin-top: 24rpx; text-align: center; }
</style>
