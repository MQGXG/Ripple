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
      path: '/:pathMatch(.*)*',
      name: 'not-found',
      component: () => import('@/pages/NotFoundPage.vue'),
    },
  ],
})

export default router
