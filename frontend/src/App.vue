<script>
export default {
  onLaunch() {},
}
</script>

<style>
/* 全局样式（H5 与小程序通用） */
page {
  background: #f5f2ec;
  color: #16202b;
  font-size: 30rpx;
  line-height: 1.6;
}
.page { padding: 24rpx 28rpx 80rpx; }
.card {
  background: #ffffff;
  border: 1rpx solid #e2dbcd;
  border-radius: 22rpx;
  padding: 28rpx;
  margin-bottom: 22rpx;
  box-shadow: 0 2rpx 16rpx rgba(20, 32, 44, 0.05);
}
.h1 { font-size: 44rpx; font-weight: 700; letter-spacing: 1rpx; }
.h2 { font-size: 34rpx; font-weight: 700; margin: 28rpx 0 16rpx; }
.muted { color: #6b7785; font-size: 26rpx; }
.small { font-size: 24rpx; }
.bold { font-weight: 700; }
.row { display: flex; align-items: center; }
.between { justify-content: space-between; }
.wrap { flex-wrap: wrap; }
.grow { flex: 1; min-width: 0; }
.mt8 { margin-top: 8rpx; }
.mt16 { margin-top: 16rpx; }
.mt24 { margin-top: 24rpx; }

/* 按钮 */
.btn {
  display: inline-flex; align-items: center; justify-content: center;
  padding: 18rpx 36rpx; border-radius: 999rpx;
  font-size: 30rpx; border: 1rpx solid #cfc5b0;
  background: #ffffff; color: #16202b; line-height: 1.3;
}
.btn.primary { background: #123a5e; border-color: #123a5e; color: #ffffff; }
.btn.accent { background: #c2703d; border-color: #c2703d; color: #ffffff; }
.btn.ghost { background: transparent; }
.btn.sm { padding: 10rpx 22rpx; font-size: 26rpx; }
.btn.disabled { opacity: 0.45; }
.btn.block { display: flex; width: 100%; }

/* 标签 */
.tag {
  display: inline-block; padding: 2rpx 16rpx; border-radius: 999rpx;
  background: #efe9dd; color: #3a4756; font-size: 22rpx; margin-right: 10rpx;
}
.tag.acc { background: #fbeee2; color: #c2703d; }
.tag.warn { background: #fbeaea; color: #b23a3a; }
.tag.ok { background: #e6f4ec; color: #1e7a4c; }

/* 列表行 */
.list-row {
  display: flex; align-items: flex-start; padding: 22rpx 0;
  border-bottom: 1rpx solid #ece6d9;
}
.list-row:last-child { border-bottom: none; }
.arrow { color: #a9b3bd; font-size: 28rpx; margin-left: 12rpx; }
.empty { text-align: center; color: #6b7785; padding: 60rpx 20rpx; }

/* rich-text 里的图片自适应（H5） */
/* #ifdef H5 */
uni-rich-text img { max-width: 100% !important; height: auto !important; }
uni-rich-text p { margin: 0 0 12rpx; }
/* #endif */
</style>
