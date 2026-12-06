<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { IconClipboardSearch, IconHome } from '@tabler/icons-vue'

const navItems = [
    { to: '/', label: 'Home', icon: IconHome },
    { to: '/quests', label: 'Quests', icon: IconClipboardSearch },
]
</script>

<template>
    <aside class="flex h-full w-14 flex-col gap-1 border-r bg-white p-2">
        <RouterLink v-for="item in navItems" :key="item.to" :to="item.to" :title="item.label"
            class="flex aspect-square items-center justify-center border border-solid border-black bg-white hover:bg-light-gray">
            <component :is="item.icon" size="1.25em" />
        </RouterLink>
    </aside>
</template>