import { createApp } from 'vue'
import { createPinia } from 'pinia'
import './styles/main.css'
import { initializeSettings } from './services/settings'

// 桌面应用不展示 WebView2 默认右键菜单（刷新、打印、检查等）。
window.addEventListener('contextmenu', (event) => {
  event.preventDefault()
})

async function bootstrap(): Promise<void> {
  // 先加载用户设置，再导入应用模块，保证 useAppearance 等在初始化时可同步读取。
  await initializeSettings()

  const [{ default: App }, { default: router }] = await Promise.all([
    import('./App.vue'),
    import('./app/router'),
  ])

  const app = createApp(App)
  app.use(createPinia())
  app.use(router)
  app.mount('#app')
}

void bootstrap()
