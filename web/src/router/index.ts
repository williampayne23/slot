import { createRouter, createWebHashHistory, createWebHistory, type RouteRecordRaw } from 'vue-router'
import { STANDALONE } from '@/lib/standalone'
import { isAuthenticated, restoreCredentials, setUnauthorizedHandler, setConnectionErrorHandler } from '@/api/client'
import LoginView from '@/views/LoginView.vue'
import DashboardView from '@/views/DashboardView.vue'
import PlatformView from '@/views/PlatformView.vue'
import BrowseView from '@/views/BrowseView.vue'
import FileManagerView from '@/views/FileManagerView.vue'

const make: RouteRecordRaw = { path: '/make/:game?', name: 'make', component: () => import('@/views/MakeView.vue'), props: true }

/** The build that stands alone is the Make page and nothing else. */
const alone: RouteRecordRaw[] = [
  make,
  { path: '/:pathMatch(.*)*', name: 'not-found', redirect: { name: 'make' } },
]

const router = createRouter({
  // A plain file server has no rule sending every address to the page, so the place is kept after the #.
  history: STANDALONE ? createWebHashHistory() : createWebHistory(),
  scrollBehavior(_to, _from, savedPosition) {
    return savedPosition ?? { top: 0 }
  },
  routes: STANDALONE ? alone : [
    { path: '/', name: 'login', component: LoginView },
    { path: '/dashboard/:tab?', name: 'dashboard', component: DashboardView, props: true },
    { path: '/tools/files', name: 'tools-files', component: FileManagerView },
    { path: '/tools/boot-logo', name: 'boot-logo', component: () => import('@/views/BootLogoView.vue') },
    { path: '/platform/GBAV', redirect: '/platform/GBA/video' },
    { path: '/platform/:tag', name: 'platform', component: PlatformView, props: true },
    {
      path: '/platform/:tag/bios',
      name: 'platform-bios',
      component: PlatformView,
      props: route => ({ tag: route.params.tag, tab: 'bios' }),
    },
    {
      path: '/platform/:tag/video',
      name: 'platform-video',
      component: PlatformView,
      props: route => ({ tag: route.params.tag, tab: 'video' }),
    },
    {
      path: '/platform/:tag/bezels',
      name: 'platform-bezels',
      component: PlatformView,
      props: route => ({ tag: route.params.tag, tab: 'bezels' }),
    },
    {
      path: '/platform/:tag/game/:id/guides/:file',
      name: 'guide-view',
      component: () => import('@/views/GuideViewer.vue'),
      props: true,
    },
    {
      path: '/platform/:tag/game/:id/:tab?',
      name: 'game',
      component: () => import('@/views/GameDetailView.vue'),
      props: true,
    },
    make,
    { path: '/browse/:resource/:tag', name: 'browse', component: BrowseView, props: true },
    { path: '/browse/:resource', name: 'browse-flat', component: BrowseView, props: true },
    { path: '/view', name: 'file-view', component: () => import('@/views/FileViewer.vue'), props: route => ({ ...route.query }) },
    { path: '/:pathMatch(.*)*', name: 'not-found', redirect: { name: 'dashboard' } },
  ],
})

router.beforeEach((to) => {
  if (STANDALONE) return
  if (to.name !== 'login' && !isAuthenticated()) {
    if (!restoreCredentials()) {
      return { name: 'login', query: { redirect: to.fullPath } }
    }
  }
})

setUnauthorizedHandler(() => {
  const current = router.currentRoute.value
  if (current.name === 'login') return
  router.push({ name: 'login', query: { redirect: current.fullPath } })
})

setConnectionErrorHandler(() => {
  const current = router.currentRoute.value
  if (current.name === 'login') return
  router.push({ name: 'login', query: { error: 'connection', redirect: current.fullPath } })
})

export default router
