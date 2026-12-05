import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import router from './app/router'
import './styles/main.css'

const app = createApp(App)

// 桌面应用不展示 WebView2 默认右键菜单（刷新、打印、检查等）。
window.addEventListener('contextmenu', (event) => {
  event.preventDefault()
})

app.use(createPinia())
app.use(router)
app.mount('#app')
