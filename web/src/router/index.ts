import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from '@/stores/auth'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/login',
      name: 'login',
      component: () => import('@/pages/LoginPage.vue'),
      meta: { guest: true },
    },
    {
      path: '/register',
      name: 'register',
      component: () => import('@/pages/RegisterPage.vue'),
      meta: { guest: true },
    },
    {
      path: '/',
      name: 'home',
      component: () => import('@/layouts/MainLayout.vue'),
      meta: { auth: true },
      children: [
        {
          path: '',
          name: 'notes',
          component: () => import('@/pages/NotesPage.vue'),
        },
        {
          path: 'blog',
          name: 'my-blog',
          component: () => import('@/pages/BlogListPage.vue'),
        },
        {
          path: 'share',
          name: 'share',
          component: () => import('@/pages/SharePage.vue'),
        },
        {
          path: 'admin',
          name: 'admin',
          component: () => import('@/pages/AdminPage.vue'),
          meta: { admin: true },
        },
      ],
    },
    {
      path: '/blog/:userId',
      name: 'blog',
      component: () => import('@/pages/BlogListPage.vue'),
    },
    {
      path: '/blog/post/:id',
      name: 'blog-post',
      component: () => import('@/pages/BlogPostPage.vue'),
    },
  ],
})

router.beforeEach((to) => {
  const auth = useAuthStore()
  if (to.meta.auth && !auth.isLoggedIn) {
    return { name: 'login' }
  }
  if (to.meta.guest && auth.isLoggedIn) {
    return { name: 'home' }
  }
  if (to.meta.admin && !auth.isAdmin) {
    return { name: 'notes' }
  }
})

export default router