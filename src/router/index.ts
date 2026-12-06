import { createRouter, createWebHashHistory, type RouteRecordRaw } from 'vue-router'
import QuestListView from '@/views/QuestListView.vue'

const routes: RouteRecordRaw[] = [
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