import { createRouter, createWebHashHistory } from 'vue-router'
import LibraryPage from '@/features/library/pages/LibraryPage.vue'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      name: 'library',
      component: LibraryPage,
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
      path: '/tasks',
      name: 'tasks',
      component: () => import('@/features/tasks/pages/TasksPage.vue'),
    },
    {
      path: '/:pathMatch(.*)*',
      name: 'not-found',
      component: () => import('@/pages/NotFoundPage.vue'),
    },
  ],
})

export default router
