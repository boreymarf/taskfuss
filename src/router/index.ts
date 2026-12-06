import { createRouter, createWebHashHistory, type RouteRecordRaw } from 'vue-router'
import QuestListView from '@/views/QuestListView.vue'
import HomeView from '@/views/HomeView.vue'

const routes: RouteRecordRaw[] = [
  {
    path: '/',
    name: "home",
    component: HomeView,
  },
  {
    path: '/quests',
    name: 'quests',
    component: QuestListView,
  },
]

const router = createRouter({
  history: createWebHashHistory(),
  routes,
})

export default router