import { defineConfig } from 'vite'
import uni from '@dcloudio/vite-plugin-uni'

// 开发时把 /api /data /images 代理到本机 Rust 后端（8096）
export default defineConfig({
  plugins: [uni()],
  server: {
    port: 5173,
    proxy: {
      '/api': 'http://127.0.0.1:8096',
      '/data': 'http://127.0.0.1:8096',
      '/images': 'http://127.0.0.1:8096',
    },
  },
})
