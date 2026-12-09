import { createRouter, createWebHashHistory } from 'vue-router'
import HomePage from '@/features/library/pages/HomePage.vue'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      name: 'home',
      component: HomePage,
    },
    {
      path: '/library',
      name: 'library',
      component: () => import('@/features/library/pages/LibraryPage.vue'),
    },
    {
      path: '/writer',
      name: 'writer-desk',
      component: () => import('@/features/writer/pages/WriterDeskPage.vue'),
    },
    {
      path: '/writer/memos',
      name: 'writer-memos',
      component: () => import('@/features/writer/pages/WriterMemosPage.vue'),
    },
    {
      path: '/writer/sort',
      name: 'writer-sort',
      component: () => import('@/features/writer/pages/WriterSortPage.vue'),
    },
    {
      path: '/writer/works/:workId',
      name: 'writer-work',
      component: () => import('@/features/writer/pages/WriterPage.vue'),
    },
    {
      path: '/zhiwei',
      name: 'zhiwei',
      component: () => import('@/features/zhiwei/pages/ZhiweiPage.vue'),
    },
    {
      path: '/tasks',
      name: 'tasks',
      component: () => import('@/features/tasks/pages/TasksPage.vue'),
    },
    {
      path: '/stats',
      name: 'stats',
      component: () => import('@/features/stats/pages/StatsPage.vue'),
    },
    {
      path: '/search',
      name: 'search',
      component: () => import('@/features/search/pages/SearchPage.vue'),
    },
    {
      path: '/settings',
      name: 'settings',
      component: () => import('@/features/settings/pages/SettingsPage.vue'),
    },
    {
      path: '/read/:id',
      name: 'reader',
      component: () => import('@/features/reader/pages/ReaderPage.vue'),
    },
    {
      path: '/books/:id',
      name: 'book-detail',
      component: () => import('@/features/library/pages/BookDetailPage.vue'),
    },
    {
      path: '/:pathMatch(.*)*',
      name: 'not-found',
      component: () => import('@/pages/NotFoundPage.vue'),
    },
  ],
})

export default router
